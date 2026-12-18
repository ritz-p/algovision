use super::*;
use syn::{FnArg, ItemFn, ReturnType, Type};

const MAX_DEPTH: usize = 32;

pub fn cost(v: &Value) -> usize {
    match v {
        Value::Composite(c) => 32 + c.items.iter().map(cost).sum::<usize>(),
        Value::Text(t) => t.len() * 6 + 8,
        Value::Array(a) => 16 * a.len(),
        Value::Matrix { data, .. } => 16 * data.len(),
        _ => 16,
    }
}

enum Kind {
    Container(Shape),
    Text,
    Character,
    Int,
    Bool,
    Vector,
    Optional,
    Outcome,
}
pub fn integer_type(t: &Type) -> bool {
    matches!(kind(t), Ok(Kind::Int))
}
fn referenced(t: &syn::TypeReference) -> Result<Kind> {
    if let Type::Slice(a) = t.elem.as_ref() {
        if integer_type(&a.elem) {
            return Ok(Kind::Vector);
        }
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

fn kind(ty: &Type) -> Result<Kind> {
    if let Type::Tuple(t) = ty {
        if (1..=64).contains(&t.elems.len()) && t.elems.iter().all(integer_type) {
            return Ok(Kind::Container(Shape::Tuple(t.elems.len())));
        }
    }
    if let Type::Path(p) = ty {
        if let Some(id) = p.path.get_ident() {
            match id.to_string().as_str() {
                "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                    return Ok(Kind::Int)
                }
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
                    ("Vec", [Ty(t)]) if integer_type(t) => return Ok(Kind::Vector),
                    ("Vec", [Ty(t)]) => tuple_width(t).map(Shape::TupleVec),
                    ("VecDeque", [Ty(t)]) if integer_type(t) => Some(Shape::Deque),
                    ("VecDeque", [Ty(t)]) => tuple_width(t).map(Shape::TupleDeque),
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

// A flat array alone does not distinguish maps, queues, tuples and sets.
// Resolve untyped empty constructors against the signature at the boundary.
fn checked(kind: Kind, mut v: Value, actual: &Shape, s: Span) -> Result<(Value, Shape)> {
    let mismatch = || err(s, "関数で指定した型と値が異なります");
    if let Kind::Container(expected) = kind {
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
                        | (Shape::Plain, Shape::TupleVec(_))
                )
        {
            return Ok((v, expected));
        }
        return Err(mismatch());
    }
    if matches!((kind,&v),
        (Kind::Text, Value::Text(_))
            | (Kind::Character, Value::Character(_))
            | (Kind::Optional, Value::Optional(_))
            | (Kind::Outcome, Value::Outcome(_))
            | (Kind::Int, Value::Int(_))
            | (Kind::Bool, Value::Bool(_))
            | (Kind::Vector, Value::Array(_)) if matches!(actual,Shape::Plain|Shape::Reference)
    ) {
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
        let pos = at.byte_range().start;
        self.scopes
            .iter()
            .rev()
            .filter(|(range, _)| range.contains(&pos))
            .find_map(|(_, defs)| defs.get(name).copied())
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

    pub fn call(&mut self, c: &syn::ExprCall) -> Result<Option<(Value, Shape)>> {
        let s = c.span();
        if let Expr::Path(p) = &*c.func {
            let path = input::path(&p.path);
            if path.contains("::")
                || (!self.functions.contains_key(&path)
                    && self.local_functions.resolve(&path, c.func.span()).is_none())
            {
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
            let mut borrow = None;
            let (value, mutable, fixed, shape) = if let Type::Reference(t) = &*p.ty {
                frame.reference_params.insert(name.clone());
                let change = t.mutability.is_some();
                if !change
                    && matches!(referenced(t)?, Kind::Vector)
                    && matches!(e,Expr::Reference(r) if r.mutability.is_none()&&matches!(&*r.expr,Expr::Index(i) if matches!(*i.index,Expr::Range(_))))
                {
                    let value = self.eval(e)?;
                    if !matches!(value, Value::Array(_)) {
                        return Err(err(s, "整数列のスライスが必要です"));
                    }
                    (value, false, true, Shape::Reference)
                } else {
                    let (original, requested) = match e {
                        Expr::Reference(r) => (ident(&r.expr)?, r.mutability.is_some()),
                        Expr::Path(_)
                            if self.reference_param(&ident(e)?)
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
                        (
                            v,
                            if shape == Shape::Plain {
                                Shape::Reference
                            } else {
                                shape
                            },
                        )
                    };
                    if change {
                        write_back.push((original.clone(), name.clone(), layout.clone()))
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
                let (v, source) = self.initializer(e)?;
                let (v, layout) = checked(kind(&p.ty)?, v, &source, e.span())?;
                if !matches!(layout, Shape::Plain | Shape::Tuple(_)) {
                    if let Expr::Path(_) = unparen(e) {
                        let src = ident(unparen(e))?;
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
                    }
                }
                (v, mutable, false, layout)
            };
            let data = std::mem::take(&mut self.pending);
            let cost_inputs = flow::input_cost(&data);
            self.budget = self
                .budget
                .checked_sub(cost_inputs)
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            sources.push(algovision_trace::Argument {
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
        for (name, param, layout) in write_back {
            let (value, origin) = frame.hidden_refs.get(&param).cloned().unwrap_or_else(|| {
                (
                    frame.vars[&param].value.clone(),
                    frame.versions.get(&param).map(|w| w.last),
                )
            });
            let dst = self.writable(&name, s)?;
            if layout != Shape::Reference {
                dst.shape = layout;
            }
            if dst.value != value {
                dst.value = value.clone();
                self.pending = Inputs {
                    direct_binding: true,
                    ..Default::default()
                };
                if let Some(origin) = origin {
                    self.add_origin(origin);
                }
                self.emit(s, Action::VariableChanged { name, value })?;
            }
        }
        self.pending = outer;
        if result.is_some() {
            self.add_origin(returned);
        }
        Ok(result)
    }
}
