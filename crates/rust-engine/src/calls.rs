use super::*;
use syn::{FnArg, ItemFn, ReturnType, Type};

pub(super) const MAX_DEPTH: usize = 32;

pub fn cost(v: &Value) -> usize {
    match v {
        Value::Composite(c) => 32 + c.items.iter().map(cost).sum::<usize>(),
        Value::Text(t) => t.len() * 6 + 8,
        Value::Array(a) => 16 * a.len(),
        Value::Matrix { data, .. } => 16 * data.len(),
        _ => 16,
    }
}

pub(super) enum Kind {
    Container(Shape),
    Float,
    UnsignedWide,
    Grid(Shape),
    Typed(Form, Vec<Kind>),
    Text,
    Character,
    Int,
    Bool,
    Vector,
    Optional,
    Outcome,
}
pub fn integer_type(t: &Type) -> bool {
    matches!(t,Type::Path(p) if p.path.get_ident().is_some_and(|id| matches!(id.to_string().as_str(),
    "i8"|"i16"|"i32"|"i64"|"isize"|"u8"|"u16"|"u32"|"u64"|"usize"|"i128"|"u128")))
}
fn is_str(t: &Type) -> bool {
    matches!(t,Type::Path(p) if p.path.is_ident("str"))
}
fn referenced(t: &syn::TypeReference) -> Result<Kind> {
    if let Type::Slice(a) = t.elem.as_ref() {
        return vector(&a.elem);
    }
    if is_str(&t.elem) && t.mutability.is_none() {
        return Ok(Kind::Text);
    }
    kind(&t.elem)
}
fn tuple_width(t: &Type) -> Option<usize> {
    if let Type::Tuple(tuple) = t {
        let w = tuple.elems.len();
        if (2..=4).contains(&w) && tuple.elems.iter().all(integer_type) {
            return Some(w);
        }
    }
    None
}

fn vector(t: &Type) -> Result<Kind> {
    if integer_type(t) {
        return Ok(Kind::Vector);
    }
    if let Some(n) = tuple_width(t) {
        return Ok(Kind::Container(Shape::TupleVec(n)));
    }
    Ok(match kind(t)? {
        Kind::Character => Kind::Container(Shape::Chars),
        Kind::Bool => Kind::Container(Shape::Bools),
        Kind::Vector => Kind::Grid(Shape::Plain),
        Kind::Container(shape @ (Shape::Chars | Shape::Bools | Shape::TupleVec(2))) => {
            Kind::Grid(shape)
        }
        item => Kind::Typed(Form::Vector, vec![item]),
    })
}

pub(super) fn kind(ty: &Type) -> Result<Kind> {
    if let Type::Tuple(t) = ty {
        if (1..=64).contains(&t.elems.len()) && t.elems.iter().all(integer_type) {
            return Ok(Kind::Container(Shape::Tuple(t.elems.len())));
        }
        if (1..=64).contains(&t.elems.len()) {
            return Ok(Kind::Typed(
                Form::Tuple,
                t.elems.iter().map(kind).collect::<Result<_>>()?,
            ));
        }
    }
    if let Type::Path(p) = ty {
        if let Some(id) = p.path.get_ident() {
            match id.to_string().as_str() {
                "u128" => return Ok(Kind::UnsignedWide),
                _ if integer_type(ty) => return Ok(Kind::Int),
                "f64" => return Ok(Kind::Float),
                "bool" => return Ok(Kind::Bool),
                "String" => return Ok(Kind::Text),
                "char" => return Ok(Kind::Character),
                _ => (),
            }
        }
        let path = input::path(&p.path);
        let name = path.strip_prefix("std::collections::").unwrap_or(&path);
        if let Some(seg) = p.path.segments.last() {
            if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
                use syn::GenericArgument::Type as Ty;
                let args = a.args.iter().collect::<Vec<_>>();
                let shape = match (name, args.as_slice()) {
                    ("Option", [Ty(t)]) if integer_type(t) => return Ok(Kind::Optional),
                    ("Result", [Ty(a), Ty(b)]) if integer_type(a) && integer_type(b) => {
                        return Ok(Kind::Outcome)
                    }
                    ("Vec", [Ty(t)]) => return vector(t),
                    ("VecDeque", [Ty(t)]) if integer_type(t) => Some(Shape::Deque),
                    ("VecDeque", [Ty(t)]) => {
                        return Ok(if let Some(n) = tuple_width(t) {
                            Kind::Container(Shape::TupleDeque(n))
                        } else {
                            Kind::Typed(Form::Queue, vec![kind(t)?])
                        })
                    }
                    ("BTreeSet", [Ty(t)]) if integer_type(t) => Some(Shape::OrderedSet(1)),
                    ("BTreeSet", [Ty(t)]) => tuple_width(t).map(Shape::OrderedSet),
                    ("HashSet", [Ty(t)]) if integer_type(t) => Some(Shape::Set),
                    ("BinaryHeap", [Ty(t)]) if integer_type(t) => Some(Shape::Heap),
                    ("BTreeMap" | "HashMap", [Ty(a), Ty(b)])
                        if integer_type(a) && integer_type(b) =>
                    {
                        Some(if name == "BTreeMap" {
                            Shape::OrderedMap
                        } else {
                            Shape::Map
                        })
                    }
                    ("HashSet", [Ty(t)]) => return Ok(Kind::Typed(Form::Set, vec![kind(t)?])),
                    ("HashMap", [Ty(a), Ty(b)]) => {
                        return Ok(Kind::Typed(Form::Map, vec![kind(a)?, kind(b)?]))
                    }
                    _ => None,
                };
                if let Some(layout) = shape {
                    return Ok(Kind::Container(layout));
                }
            }
        }
    }
    Err(err(
        ty.span(),
        "関数の引数または戻り値に未対応の型が指定されています",
    ))
}

impl Kind {
    fn accepts(&self, value: &Value) -> bool {
        match (self, value) {
            (Self::Typed(form, kinds), Value::Composite(c)) => {
                c.form == *form
                    && (*form != Form::Tuple || c.items.len() == kinds.len())
                    && c.items.len() % kinds.len() == 0
                    && c.items
                        .iter()
                        .zip(kinds.iter().cycle())
                        .all(|(v, k)| k.accepts(v))
            }
            (Self::Container(Shape::Chars | Shape::Bools), Value::Array(a)) => a.is_empty(),
            (Self::Container(Shape::Chars), Value::Composite(c)) => {
                c.form == Form::Vector && c.items.iter().all(|v| matches!(v, Value::Character(_)))
            }
            (Self::Container(Shape::Bools), Value::Composite(c)) => {
                c.form == Form::Vector && c.items.iter().all(|v| matches!(v, Value::Bool(_)))
            }
            (Self::Container(Shape::Set), Value::Composite(c)) => {
                c.form == Form::Set && c.items.iter().all(|v| matches!(v, Value::Int(_)))
            }
            (Self::Container(Shape::Tuple(n)), Value::Composite(c)) => {
                c.form == Form::Tuple
                    && c.items.len() == *n
                    && c.items.iter().all(|v| matches!(v, Value::Int(_)))
            }
            (Self::UnsignedWide, Value::Int(v)) => *v >= 0,
            (Self::Float, Value::Float(_))
            | (Self::Text, Value::Text(_))
            | (Self::Character, Value::Character(_))
            | (Self::Optional, Value::Optional(_))
            | (Self::Outcome, Value::Outcome(_))
            | (Self::Int, Value::Int(_))
            | (Self::Bool, Value::Bool(_))
            | (Self::Vector, Value::Array(_)) => true,
            _ => false,
        }
    }
}

// A flat array alone does not distinguish maps, queues, tuples and sets.
// Resolve untyped empty constructors against the signature at the boundary.
pub(super) fn checked(kind: Kind, mut v: Value, actual: &Shape, s: Span) -> Result<(Value, Shape)> {
    let mismatch = || err(s, "関数で指定した型と値が異なります");
    if let Kind::Grid(expected) = &kind {
        // Empty rows have offsets but no cells to infer the element type from.
        let row = match expected {
            Shape::Plain => RowKind::Numbers,
            Shape::Chars => RowKind::Chars,
            Shape::Bools => RowKind::Bools,
            Shape::TupleVec(2) => RowKind::Weighted,
            _ => return Err(mismatch()),
        };
        if let Value::Array(data) = &v {
            if data.is_empty() {
                match actual {
                    Shape::Plain => return Ok((v, Shape::Segments(row, vec![0]))),
                    Shape::Segments(RowKind::Numbers, offsets) => {
                        return Ok((v, Shape::Segments(row, offsets.clone())))
                    }
                    _ => (),
                }
            }
        }
        let valid = match (&v, actual) {
            (Value::Matrix { .. }, Shape::Plain | Shape::Chars | Shape::Bools) => {
                actual == expected
            }
            (Value::Array(_), Shape::Segments(kind, _)) => *kind == row,
            _ => false,
        };
        return if valid {
            Ok((v, actual.clone()))
        } else {
            Err(mismatch())
        };
    }
    if let Kind::Typed(form, kinds) = &kind {
        if let (Form::Queue, Shape::Vacant(default), [item]) = (form, actual, kinds.as_slice()) {
            if !item.accepts(default) {
                return Err(mismatch());
            }
            if matches!(&v,Value::Composite(c) if c.form==Form::Queue&&c.items.is_empty()) {
                return Ok((v, actual.clone()));
            }
        }
        if matches!(
            (form, actual, kinds.as_slice()),
            (
                Form::Vector,
                Shape::Segments(RowKind::Text, _),
                [Kind::Text]
            )
        ) {
            return Ok((v, actual.clone()));
        }
        if matches!(&v,Value::Array(a) if a.is_empty())
            && matches!(
                (actual, form),
                (Shape::Set, Form::Set)
                    | (Shape::EmptyDeque, Form::Queue)
                    | (Shape::Map, Form::Map)
                    | (Shape::Plain, Form::Vector)
            )
        {
            v = composite::group(*form, vec![]);
        }
        return if kind.accepts(&v) {
            Ok((v, Shape::Composite))
        } else {
            Err(mismatch())
        };
    }
    if let Kind::Container(expected) = kind {
        // Nested vectors carry tagged elements. Standalone vectors use a flat
        // array plus an element shape, including after cloning a map entry.
        if let (Shape::Chars | Shape::Bools, Value::Composite(c)) = (&expected, &v) {
            let cells = composite::vector_cells(c, &expected).ok_or_else(mismatch)?;
            return Ok((Value::Array(cells), expected));
        }
        if let (Shape::TupleVec(width), Value::Matrix { data, cols }) = (&expected, &mut v) {
            if width == cols && matches!(actual, Shape::Tuples | Shape::Pairs | Shape::Plain) {
                v = Value::Array(std::mem::take(data));
                return Ok((v, expected));
            }
        }
        let Value::Array(data) = &v else {
            return Err(mismatch());
        };
        if *actual == expected
            || matches!((actual,&expected),(Shape::RefTuple(a),Shape::Tuple(b)) if a==b)
            || data.is_empty()
                && matches!(
                    (actual, &expected),
                    (Shape::OrderedSet(0), Shape::OrderedSet(_))
                        | (Shape::EmptyDeque, Shape::Deque | Shape::TupleDeque(_))
                        | (
                            Shape::Plain,
                            Shape::TupleVec(_) | Shape::Bools | Shape::Chars
                        )
                )
        {
            return Ok((v, expected));
        }
        return Err(mismatch());
    }
    if matches!(actual, Shape::Plain | Shape::Reference) && kind.accepts(&v) {
        Ok((v, Shape::Plain))
    } else {
        Err(mismatch())
    }
}
pub fn definitions(file: &syn::File) -> Result<HashMap<String, &ItemFn>> {
    let mut defs = HashMap::new();
    for item in &file.items {
        if matches!(
            item,
            syn::Item::Use(_) | syn::Item::Struct(_) | syn::Item::Const(_)
        ) {
            continue;
        }
        let syn::Item::Fn(f) = item else {
            return Err(err(
                item.span(),
                "未対応: トップレベルには関数のみ定義できます",
            ));
        };
        let name = validate(f)?;
        if !file.attrs.is_empty() {
            return Err(err(file.span(), "未対応の関数定義です"));
        }
        if defs.insert(name, f).is_some() {
            return Err(err(f.sig.span(), "関数名が重複しています"));
        }
    }
    Ok(defs)
}

fn validate(f: &ItemFn) -> Result<String> {
    let sig = &f.sig;
    let name = sig.ident.to_string();
    if name.len() > 80
        || sig.asyncness.is_some()
        || sig.unsafety.is_some()
        || sig.constness.is_some()
        || sig.abi.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || !f.attrs.is_empty()
    {
        return Err(err(sig.span(), "未対応の関数定義です"));
    }
    if name == "main" && (!sig.inputs.is_empty() || !matches!(sig.output, ReturnType::Default)) {
        return Err(err(sig.span(), "main に引数と戻り値は指定できません"));
    }
    if let ReturnType::Type(_, t) = &sig.output {
        kind(t)?;
    }
    let mut names = std::collections::HashSet::new();
    for arg in &sig.inputs {
        let FnArg::Typed(p) = arg else {
            return Err(err(arg.span(), "未対応の引数です"));
        };
        let (n, _) = binding(&p.pat)?;
        if n.len() > 80 || !names.insert(n) {
            return Err(err(arg.span(), "引数名が重複しているか長すぎます"));
        }
        if let Type::Reference(r) = &*p.ty {
            referenced(r)?;
        } else {
            kind(&p.ty)?;
        }
    }

    Ok(name)
}

// A block item is visible throughout its lexical block, including in macro
// arguments parsed later. Never look it up through the dynamic caller stack.
#[derive(Default)]
pub(super) struct LocalFunctions<'a> {
    scopes: Vec<(std::ops::Range<usize>, HashMap<String, &'a ItemFn>)>,
}
impl<'a> LocalFunctions<'a> {
    pub fn collect(file: &'a syn::File, arguments: &'a [Expr]) -> Result<Self> {
        #[derive(Default)]
        struct Blocks<'a>(Vec<&'a syn::Block>);
        impl<'a> syn::visit::Visit<'a> for Blocks<'a> {
            fn visit_block(&mut self, block: &'a syn::Block) {
                self.0.push(block);
                syn::visit::visit_block(self, block)
            }
        }
        let mut blocks = Blocks::default();
        syn::visit::Visit::visit_file(&mut blocks, file);
        for expr in arguments {
            syn::visit::Visit::visit_expr(&mut blocks, expr);
        }
        let mut scopes = vec![];
        for block in blocks.0 {
            let mut defs = HashMap::new();
            for stmt in &block.stmts {
                let syn::Stmt::Item(syn::Item::Fn(f)) = stmt else {
                    continue;
                };
                let name = validate(f)?;
                if name.starts_with("__av_") || name == "main" {
                    return Err(err(f.sig.span(), "予約された関数名です"));
                }
                if defs.insert(name, f).is_some() {
                    return Err(err(f.sig.span(), "同じブロックで関数名が重複しています"));
                }
            }
            if !defs.is_empty() {
                scopes.push((block.brace_token.span.join().byte_range(), defs));
            }
        }
        Ok(Self { scopes })
    }
    pub(super) fn resolve(&self, name: &str, at: Span) -> Option<&'a ItemFn> {
        self.scoped(name, at).map(|(_, f)| f)
    }
    fn scoped(&self, name: &str, at: Span) -> Option<(usize, &'a ItemFn)> {
        let pos = at.byte_range().start;
        self.scopes
            .iter()
            .rev()
            .filter(|(range, _)| range.contains(&pos))
            .find_map(|(range, defs)| Some((range.start, *defs.get(name)?)))
    }
}
fn unparen(mut expr: &Expr) -> &Expr {
    while let Expr::Paren(p) = expr {
        expr = &p.expr;
    }
    expr
}
impl Machine<'_> {
    pub(super) fn assign_collection(&mut self, name: String, expr: &Expr, s: Span) -> Result<()> {
        let layout = self.writable(&name, s)?.shape.clone();
        let (value, shape) = self.initializer(expr)?;
        let target = match (&layout, &shape) {
            (Shape::OrderedSet(0), Shape::OrderedSet(_))
            | (Shape::EmptyDeque, Shape::Deque | Shape::TupleDeque(_)) => shape.clone(),
            _ => layout,
        };
        // A call on the right may have consumed the old binding (s = update(s)).
        if let Some(frame) = self.frames[self.base..]
            .iter_mut()
            .rev()
            .find(|f| f.vars.contains_key(&name))
        {
            frame.moved.remove(&name);
        }
        if matches!(target, Shape::Composite | Shape::Vacant(_)) {
            let dst = self.writable(&name, s)?;
            if dst.fixed {
                return Err(err(s, "固定長配列は置換できません"));
            }
            let next = composite::replacement(&dst.value, value, shape.clone(), s)?;
            dst.shape = if matches!(next, Value::Optional(None))
                || matches!(&next,Value::Composite(c) if c.items.is_empty())
            {
                if matches!(shape, Shape::Vacant(_)) {
                    shape
                } else {
                    composite::vacant_shape(&dst.value, &dst.shape)
                }
            } else {
                composite::item_kind(&next)
            };
            dst.value = next;
            return self.commit_composite(&name, s);
        }
        let (value, layout) = checked(Kind::Container(target), value, &shape, s)?;
        let dst = self.writable(&name, s)?;
        dst.shape = layout;
        dst.value = value.clone();
        self.emit(s, Action::VariableChanged { name, value })
    }
    pub(super) fn transfer_argument(&mut self, e: &Expr, copy_fixed: bool) -> Result<()> {
        if !matches!(unparen(e), Expr::Path(_)) {
            return Ok(());
        }
        let src = ident(unparen(e))?;
        if copy_fixed && self.variable(&src, e.span())?.fixed {
            return Ok(());
        }
        let owner = self.frames[self.base..]
            .iter_mut()
            .rev()
            .find(|f| f.vars.contains_key(&src))
            .ok_or_else(|| err(e.span(), "コレクションが見つかりません"))?;
        if owner.reference_params.contains(&src)
            || owner.loans.get(&src).is_some_and(|v| !v.is_empty())
        {
            return Err(err(e.span(), "借用中のコレクションは移動できません"));
        }
        owner.moved.insert(src.clone());
        self.pending.moved = Some((src, owner.id));
        Ok(())
    }
    pub(super) fn reference_param(&self, name: &str) -> bool {
        self.frames[self.base..]
            .iter()
            .rev()
            .find(|frame| frame.vars.contains_key(name))
            .is_some_and(|frame| frame.reference_params.contains(name))
    }

    pub(super) fn call_value(
        &mut self,
        c: &syn::ExprCall,
        dest: Option<&mut Shape>,
    ) -> Result<Value> {
        let (v, shape) = self
            .call(c)?
            .ok_or_else(|| err(c.span(), "この関数には戻り値がありません"))?;
        if let Some(out) = dest {
            *out = shape;
        }
        Ok(v)
    }

    pub(super) fn callable_owner(&self, path: &str, at: Span) -> Option<&Frame> {
        let item = self.local_functions.scoped(path, at);
        self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.closures.contains_key(path) || f.vars.contains_key(path))
            // Items shadow outer bindings from the start of the block.
            // A subsequent let in that block can in turn shadow the item.
            .filter(|f| {
                item.is_none_or(|(start, _)| {
                    f.binding_positions
                        .get(path)
                        .is_some_and(|&pos| pos >= start)
                })
            })
    }

    pub fn call(&mut self, c: &syn::ExprCall) -> Result<Option<(Value, Shape)>> {
        let s = c.span();
        if let Expr::Path(p) = &*c.func {
            let path = input::path(&p.path);
            let item = self.local_functions.scoped(&path, c.func.span());
            if let Some(owner) = self.callable_owner(&path, c.func.span()) {
                if let Some(closure) = owner.closures.get(&path) {
                    return self.call_closure(path, closure.clone(), c);
                }
                return Err(err(s, "この変数は関数ではありません"));
            }
            if path.contains("::") || (!self.functions.contains_key(&path) && item.is_none()) {
                if let Some(result) = self.builtin_call(&path, c)? {
                    return Ok(Some(result));
                }
            }
        }
        let function = ident(&c.func)?;
        let f = self
            .local_functions
            .resolve(&function, c.func.span())
            .or_else(|| self.functions.get(&function).copied())
            .ok_or_else(|| err(s, format!("未定義の関数です: {function}")))?;
        if function == "main" {
            return Err(err(s, "main は呼び出せません"));
        }
        if f.sig.inputs.len() != c.args.len() {
            return Err(err(s, "関数の引数の数が異なります"));
        }
        if self.calls.len() >= MAX_DEPTH {
            return Err(err(
                s,
                "呼び出し深度の上限（32 段）に達しました。再帰の終了条件を確認してください",
            ));
        }
        // Evaluate arguments in the caller, including any calls inside those expressions.
        let outer = std::mem::take(&mut self.pending);
        let mut sources = Vec::new();
        let mut frame = Frame::default();
        let mut args = Vec::new();
        let mut borrowed = Vec::new();
        let mut write_back = vec![];
        let mut available = self.budget;
        for (p, e) in f.sig.inputs.iter().zip(&c.args) {
            let FnArg::Typed(p) = p else {
                return Err(err(s, "引数が不正です"));
            };
            let (name, mutable) = binding(&p.pat)?;
            let declared = match &*p.ty {
                Type::Reference(r) => &*r.elem,
                other => other,
            };
            if let Some(fields) = scalars::tuple_annotation(declared) {
                frame.tuple_types.insert(name.clone(), fields);
            }
            if let Some(ty) = scalars::declared_integer(declared) {
                frame.integer_types.insert(name.clone(), ty);
            }
            if let Some(ty) = scalars::error_hint(declared) {
                frame.error_types.insert(name.clone(), ty);
            }
            let mut borrow = None;
            let (value, mutable, fixed, shape) = if let Type::Reference(t) = &*p.ty {
                frame.reference_params.insert(name.clone());
                let change = t.mutability.is_some();
                let slice = matches!(e,Expr::Reference(r) if r.mutability.is_none()&&matches!(&*r.expr,Expr::Index(i) if matches!(*i.index,Expr::Range(_))));
                if !change
                    && (slice
                        || (is_str(&t.elem) && !matches!(e, Expr::Reference(_) | Expr::Path(_))))
                {
                    let (value, shape) = self.initializer(e)?;
                    let shape = if shape == Shape::SharedChars && matches!(&*t.elem, Type::Slice(_))
                    {
                        Shape::Chars
                    } else {
                        shape
                    };
                    let (value, shape) = checked(referenced(t)?, value, &shape, e.span())?;
                    (
                        value,
                        false,
                        true,
                        if shape == Shape::Plain {
                            Shape::Reference
                        } else {
                            shape
                        },
                    )
                } else {
                    let (original, requested) = match e {
                        Expr::Reference(r) => (ident(&r.expr)?, r.mutability.is_some()),
                        Expr::Path(_)
                            if is_str(&t.elem)
                                || (matches!(&*t.elem, Type::Slice(_))
                                    && self.is_shared_slice(&ident(e)?))
                                || self.reference_param(&ident(e)?)
                                || matches!(
                                    self.variable(&ident(e)?, e.span())?.shape,
                                    Shape::Reference | Shape::RefTuple(_)
                                ) =>
                        {
                            (ident(e)?, change)
                        }
                        _ => {
                            return Err(err(
                                e.span(),
                                "参照引数には &変数 または &mut 変数 が必要です",
                            ))
                        }
                    };
                    if change != requested {
                        return Err(err(e.span(), "参照の可変性または重複を確認してください"));
                    }

                    self.note(&original, None);
                    if let Some(f) = self.frames[self.base..]
                        .iter()
                        .rev()
                        .find(|f| f.vars.contains_key(&original))
                    {
                        borrow = Some(algovision_trace::Borrow {
                            name: original.clone(),
                            scope: f.id,
                            mutable: change,
                        });
                    }
                    if name == "__av_self" {
                        // self.field is lowered to an indexed read from this argument.
                        if let Shape::Record(ty) = &self.variable(&original, s)?.shape {
                            frame
                                .tuple_types
                                .insert(name.clone(), self.record_types[ty].clone());
                        } else if let Some(fields) = self.tuple_widths(unparen(e)) {
                            frame.tuple_types.insert(name.clone(), fields);
                        }
                    }
                    let v = if change {
                        &*self.writable(&original, s)?
                    } else {
                        self.variable(&original, s)?
                    };
                    let receiver = name == "__av_self"
                        && matches!(&v.shape, Shape::Record(record) if function.starts_with(&format!("__av_{}_{}_",record.len(),record)));
                    let fixed = v.fixed || matches!(&*t.elem, Type::Slice(_));
                    let (value, layout) = if receiver {
                        (v.value.clone(), Shape::Reference)
                    } else {
                        let (v, shape) =
                            checked(referenced(t)?, v.value.clone(), &v.shape, e.span())?;
                        let layout = if shape == Shape::Plain && !matches!(v, Value::Matrix { .. })
                        {
                            Shape::Reference
                        } else {
                            shape
                        };
                        (v, layout)
                    };
                    if change {
                        write_back.push((original.clone(), name.clone(), referenced(t)?))
                    }
                    let owner = self.frames[self.base..]
                        .iter_mut()
                        .rev()
                        .find(|f| f.vars.contains_key(&original))
                        .unwrap();
                    owner
                        .loans
                        .entry(original.clone())
                        .or_default()
                        .push(change);
                    borrowed.push(original);
                    (value, change, fixed, layout)
                }
            } else {
                let expected = frame
                    .integer_types
                    .get(&name)
                    .copied()
                    .map(scalars::IntType::name);
                let (v, source) = if let Some(fields) = frame.tuple_types.get(&name) {
                    self.local_tuple(e, Some(fields))?
                } else {
                    self.typed_initializer(e, expected.as_deref(), scalars::error_hint(declared))?
                };
                let (v, layout) = checked(kind(&p.ty)?, v, &source, e.span())?;
                // Plain arrays in existing lessons use copy-on-call semantics.
                if !matches!(layout, Shape::Plain | Shape::Tuple(_)) {
                    self.transfer_argument(e, false)?;
                }
                (v, mutable, false, layout)
            };
            let data = std::mem::take(&mut self.pending);
            let row_offsets = match &shape {
                Shape::Segments(_, offsets) => Some(offsets.clone()),
                _ => None,
            };
            let cost_inputs =
                flow::input_cost(&data) + row_offsets.as_ref().map_or(0, |v| v.len() * 8);
            self.budget = self
                .budget
                .checked_sub(cost_inputs)
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            sources.push(algovision_trace::Argument {
                row_offsets,
                kind: shape
                    .hint(&self.records, &value)
                    .and_then(|hint| hint.fields.get("kind").cloned()),
                moved: data.moved,
                direct_binding: flow::binding_source(e).is_some(),
                cells: data.cells,
                inputs: data.inputs,
                partial: data.partial,
                borrow,
            });
            available = available
                .checked_sub(cost(&value))
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            args.push((name.clone(), value.clone()));
            frame
                .binding_positions
                .insert(name.clone(), p.pat.span().byte_range().start);
            frame.vars.insert(
                name,
                Variable {
                    value,
                    mutable,
                    fixed,
                    shape,
                },
            );
        }
        for n in borrowed {
            let owner = self.frames[self.base..]
                .iter_mut()
                .rev()
                .find(|f| f.vars.contains_key(&n))
                .unwrap();
            owner.loans.get_mut(&n).unwrap().pop();
        }
        self.sequence += 1;
        let id = self.sequence;
        let parent = self.calls.last().copied().unwrap_or(0);
        let caller_base = self.base;
        self.base = self.frames.len();
        if let ReturnType::Type(_, t) = &f.sig.output {
            frame.return_tuple = scalars::tuple_annotation(t);
            frame.return_error = scalars::error_hint(t);
            frame.return_type = scalars::binding_hint(t)
                .as_deref()
                .and_then(scalars::IntType::named);
        }
        frame.id = id;
        self.frames.push(frame);
        self.calls.push(id);
        if self.profile.is_none() {
            self.call_blocks.insert(id, &f.block);
        }
        self.emit(
            s,
            Action::FunctionEntered {
                id,
                parent,
                function: function.clone(),
                args,
            },
        )?;
        if let Some(flow) = self.events.last_mut().and_then(|e| e.flow.as_mut()) {
            flow.args = sources;
        }
        let caller_guard = self.guard.take();
        let output = &f.sig.output;
        self.block(&f.block, matches!(output, ReturnType::Type(..)))?;
        self.check_control(s)?;
        let (end, result) = self
            .returning
            .take()
            .unwrap_or((f.block.brace_token.span.close(), None));
        let result = match (output, result) {
            (ReturnType::Type(_, ty), Some((v, shape))) => {
                Some(checked(kind(ty)?, v, &shape, end)?)
            }
            (ReturnType::Default, None) => None,
            _ => return Err(err(end, "関数の戻り値と宣言が一致しません")),
        };
        self.emit(
            end,
            Action::FunctionReturned {
                id,
                function,
                result: result.as_ref().map(|(v, _)| v.clone()),
            },
        )?;
        let frame = self
            .frames
            .pop()
            .ok_or_else(|| err(s, "関数フレームがありません"))?;
        let returned = Origin {
            step: self.events.len(),
            ..Default::default()
        };
        self.guard = caller_guard;
        self.calls.pop();
        self.base = caller_base;
        for (name, param, expected) in write_back {
            let (value, layout, origin) =
                frame.hidden_refs.get(&param).cloned().unwrap_or_else(|| {
                    (
                        frame.vars[&param].value.clone(),
                        frame.vars[&param].shape.clone(),
                        frame.versions.get(&param).map(|w| w.last),
                    )
                });
            let (value, layout) = if layout == Shape::Reference {
                (value, layout)
            } else {
                checked(expected, value, &layout, s)?
            };
            let dst = self.writable(&name, s)?;
            let changed = layout != Shape::Reference && dst.shape != layout;
            if changed {
                dst.shape = layout;
            }
            if changed || dst.value != value {
                dst.value = value.clone();
                self.pending = Inputs {
                    direct_binding: true,
                    ..Default::default()
                };
                if let Some(origin) = origin {
                    self.add_origin(origin);
                }
                self.emit(
                    s,
                    Action::VariableChanged {
                        name: name.clone(),
                        value,
                    },
                )?;
                self.update_entry(&name, s)?;
            }
        }
        self.pending = outer;
        if result.is_some() {
            self.add_origin(returned);
        }
        Ok(result)
    }
}
