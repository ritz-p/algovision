use super::*;
use algovision_trace::ViewHint;
#[derive(Clone, Default, PartialEq)]
pub(super) enum Shape {
    #[default]
    Plain,
    UnionFind,
    Mint,
    Composite,
    // Payload default for an empty typed collection or its missing option.
    Vacant(Box<Value>),
    Words(input::Cursor, Option<String>),
    Reader,
    Lines,
    LineResult,
    Chars,
    // Expression result, normalized to Chars when recorded in a local frame.
    SharedChars,
    CharOption,
    BoolOption,
    RefCharOption,
    RefBoolOption,
    Bools,
    Pairs,
    Tuples,
    Cube(usize, usize, bool),
    Segments(RowKind, Vec<usize>),
    Reference,
    Map,
    RefKeyMap,
    RefItems,
    RefCharItems,
    RefTupleItems(usize),
    DoubleRef,
    RefOption,
    RefVacant(Box<Value>),
    OrderedMap,
    OrderedSet(usize),
    EmptyDeque,
    Deque,
    TupleDeque(usize),
    TupleVec(usize),
    TupleOption(usize),
    RefTupleOption(usize),
    RefTuple(usize),
    Heap,
    MinPairs,
    MinChars,
    MinRefChars,
    NestedOrdered(Option<Box<Value>>),
    MinScalar,
    FirstReverse,
    RangeCursor(usize),
    Set,
    Tuple(usize),
    Record(String),
    Rows(String),
    Tree(String),
}
impl Shape {
    pub(super) fn borrowed_items(&self) -> bool {
        matches!(
            self,
            Self::RefItems | Self::RefCharItems | Self::RefTupleItems(_)
        )
    }
    pub(super) fn char_items(&self) -> bool {
        matches!(self, Self::Chars | Self::RefCharItems)
    }
    pub(super) fn borrowed_option(&self) -> bool {
        matches!(
            self,
            Self::RefOption | Self::RefVacant(_) | Self::RefCharOption | Self::RefBoolOption
        )
    }
    pub(super) fn character_payload(borrowed: bool) -> Self {
        if borrowed {
            Self::RefCharOption
        } else {
            Self::CharOption
        }
    }
    pub(super) fn char_option(&self) -> bool {
        matches!(self, Self::CharOption | Self::RefCharOption)
    }
    pub(super) fn bool_option(&self) -> bool {
        matches!(self, Self::BoolOption | Self::RefBoolOption)
    }
    pub fn hint(&self, defs: &HashMap<String, Vec<String>>, value: &Value) -> Option<ViewHint> {
        let (mode, reason, kind, labels) = match self {
            Self::Cube(_, _, true) => (
                "grid",
                "真偽値の三次元配列",
                "Vec<Vec<Vec<bool>>>",
                "".into(),
            ),
            Self::Bools if matches!(value, Value::Matrix { .. }) => {
                ("grid", "真偽値の二次元配列", "Vec<Vec<bool>>", "".into())
            }
            Self::Bools => ("cells", "真偽値の配列", "Vec<bool>", "".into()),
            Self::Chars if matches!(value, Value::Matrix { .. }) => {
                ("grid", "文字の二次元配列", "Vec<Vec<char>>", "".into())
            }
            Self::RefCharItems => ("cells", "文字への参照を表示", "Vec<&char>", "".into()),
            Self::Chars => ("cells", "文字配列を一文字ずつ表示", "Vec<char>", "".into()),
            Self::Segments(kind, offsets) => (
                "cells",
                "入力された行の区切り",
                kind.label(),
                offsets
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            Self::MinScalar => ("heap", "最小値を根に保持", "BinaryHeap", "".into()),
            Self::MinChars | Self::MinRefChars => (
                "cells",
                "文字と整数の最小ヒープ",
                "ReverseCharPair",
                "".into(),
            ),
            Self::FirstReverse | Self::MinPairs => {
                ("cells", "距離と頂点の最小ヒープ", "ReversePair", "".into())
            }
            Self::Heap => (
                "heap",
                "BinaryHeap の最大値を根に保持",
                "BinaryHeap",
                "".into(),
            ),
            Self::OrderedMap => ("record", "キー順のマップ", "BTreeMap", "".into()),
            Self::OrderedSet(w @ 2..=4) => (
                "list",
                "辞書順の集合",
                match w {
                    2 => "BTreeSet<(int,int)>",
                    3 => "BTreeSet<(int,int,int)>",
                    _ => "BTreeSet<(int,int,int,int)>",
                },
                "".into(),
            ),
            Self::OrderedSet(_) => ("cells", "昇順の集合", "BTreeSet", "".into()),
            Self::Set => ("cells", "HashSet の重複しない要素", "HashSet", "".into()),
            Self::Tuple(n) | Self::RefTuple(n) => (
                "record",
                "タプルの位置フィールド",
                "tuple",
                (0..*n).map(|i| i.to_string()).collect::<Vec<_>>().join(","),
            ),
            Self::Map | Self::RefKeyMap => ("record", "HashMap のキーと値", "HashMap", "".into()),
            Self::TupleVec(w) => (
                "list",
                "整数タプルの配列",
                match w {
                    2 => "Vec<(int,int)>",
                    3 => "Vec<(int,int,int)>",
                    _ => "Vec<(int,int,int,int)>",
                },
                "".into(),
            ),
            Self::TupleDeque(3) => (
                "queue",
                "整数タプルの先頭と末尾",
                "VecDeque<(int,int,int)>",
                "".into(),
            ),
            Self::TupleDeque(4) => (
                "queue",
                "整数タプルの先頭と末尾",
                "VecDeque<(int,int,int,int)>",
                "".into(),
            ),
            Self::TupleDeque(_) => (
                "queue",
                "整数ペアの先頭と末尾",
                "VecDeque<(int,int)>",
                "".into(),
            ),
            Self::EmptyDeque | Self::Deque => {
                ("queue", "VecDeque の先頭と末尾", "VecDeque", "".into())
            }
            Self::Tree(n) => (
                "grid",
                "各行が節点、子の列は行番号または −1",
                n.as_str(),
                defs.get(n)?.join(","),
            ),
            Self::Rows(n) => (
                "grid",
                "構造体配列のフィールド",
                n.as_str(),
                defs.get(n)?.join(","),
            ),
            Self::UnionFind => ("grid", "親とランク", "UnionFind", "parent,rank".into()),
            Self::Record(n) => (
                "record",
                "構造体のフィールド",
                n.as_str(),
                defs.get(n)?.join(","),
            ),
            _ => return None,
        };
        Some(ViewHint {
            mode,
            reason,
            fields: [("kind", kind.into()), ("labels", labels)].into(),
        })
    }
}
pub(super) struct RecordDefinitions {
    pub names: HashMap<String, Vec<String>>,
    pub types: HashMap<String, Vec<Option<scalars::IntType>>>,
}
pub(super) fn definitions(file: &syn::File) -> Result<RecordDefinitions> {
    let mut types = HashMap::new();
    let mut defs = HashMap::new();
    for item in &file.items {
        match item {
            syn::Item::Use(u) if !input::allowed(&u.tree) => {
                return Err(err(u.span(), "未対応の use 宣言です"))
            }
            syn::Item::Struct(d) => {
                let mut fields = Vec::new();
                if !d.generics.params.is_empty()
                    || d.fields.is_empty()
                    || d.fields.len() > 64
                    || d.ident.to_string().len() > 80
                {
                    return Err(err(
                        d.span(),
                        "構造体は 1～64 個の整数フィールドに対応します",
                    ));
                }
                for f in &d.fields {
                    let n = f
                        .ident
                        .as_ref()
                        .ok_or_else(|| err(f.span(), "名前付きフィールドが必要です"))?
                        .to_string();
                    if (!super::calls::integer_type(&f.ty) && !recursive::link(&f.ty, &d.ident))
                        || n.len() > 80
                        || fields.contains(&n)
                    {
                        return Err(err(f.span(), "重複のない整数フィールドを指定してください"));
                    }
                    fields.push(n);
                }
                types.insert(
                    d.ident.to_string(),
                    d.fields
                        .iter()
                        .map(|f| scalars::declared_integer(&f.ty))
                        .collect(),
                );
                if defs.insert(d.ident.to_string(), fields).is_some() {
                    return Err(err(d.span(), "構造体の名前が重複しています"));
                }
            }
            _ => (),
        }
    }
    Ok(RecordDefinitions { names: defs, types })
}
impl Machine<'_> {
    pub fn initializer(&mut self, e: &Expr) -> Result<(Value, Shape)> {
        self.initializer_with_hint(e, None)
    }
    pub(super) fn initializer_with_hint(
        &mut self,
        e: &Expr,
        hint: Option<&str>,
    ) -> Result<(Value, Shape)> {
        if let Expr::Paren(p) = e {
            return self.initializer_with_hint(&p.expr, hint);
        }
        if let Expr::MethodCall(m) = e {
            if m.method == "unwrap"
                && m.args.is_empty()
                && matches!(&*m.receiver,Expr::MethodCall(c) if c.method=="pop" && c.args.is_empty() && ident(&c.receiver).is_ok_and(|n|self.variable(&n,e.span()).is_ok_and(|v|v.shape==Shape::MinPairs)))
            {
                return Ok((self.eval(e)?, Shape::Tuple(2)));
            }
        }
        if let Expr::Index(row) = e {
            if let Ok(name) = ident(&row.expr) {
                if self.variable(&name, e.span())?.shape == Shape::Tuples {
                    let r = self.index(&row.index)?;
                    let items = self.tuple_row(&name, r, e.span())?;
                    let n = items.len();
                    return Ok((Value::Array(items), Shape::Tuple(n)));
                }
            }
        }
        if let Some(value) = self.io_binding(e)? {
            return Ok(value);
        }
        let s = e.span();
        if let Expr::Macro(m) = e {
            if m.mac.path.is_ident("vec") {
                let mut group =
                    proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.mac.tokens.clone());
                group.set_span(s);
                let expr = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(group).into())
                    .map_err(syntax)?;
                if matches!(&expr, Expr::Array(_)) {
                    return self.initializer_with_hint(&expr, hint);
                }
                if let Expr::Repeat(r) = &expr {
                    let empty = matches!(&*r.expr,Expr::Macro(m) if m.mac.path.is_ident("vec") && m.mac.tokens.is_empty())
                        || matches!(&*r.expr,Expr::Call(c) if c.args.is_empty() && matches!(&*c.func,Expr::Path(p) if input::path(&p.path)=="Vec::new"));
                    if empty {
                        let n = self.index(&r.len)?;
                        if n > MAX_ARRAY {
                            return Err(err(s, "行数は 8,192 までです"));
                        }
                        return Ok((
                            Value::Array(Vec::new()),
                            Shape::Segments(RowKind::Numbers, vec![0; n + 1]),
                        ));
                    }
                }
            }
        }
        if let Expr::Array(a) = e {
            if let Some(Expr::Struct(st)) = a.elems.first() {
                let n = st
                    .path
                    .get_ident()
                    .ok_or_else(|| err(s, "構造体名が必要です"))?;
                if !a
                    .elems
                    .iter()
                    .all(|e| matches!(e,Expr::Struct(k) if k.path.is_ident(n)))
                {
                    return Err(err(s, "同じ型の構造体を並べてください"));
                }
                return Ok((self.list(a.elems.iter(), s)?, Shape::Rows(n.to_string())));
            }
        }
        if let Expr::Tuple(t) = e {
            if t.elems.is_empty() || t.elems.len() > 64 {
                return Err(err(s, "タプルは整数 1 ～ 64 要素です"));
            }
            return self.tuple_value(t);
        }
        if let Expr::Struct(st) = e {
            let n = st
                .path
                .get_ident()
                .ok_or_else(|| err(s, "構造体名が必要です"))?
                .to_string();
            if self.links.contains_key(&n) {
                return self.tree_literal(n, st);
            }
            let fields = self
                .records
                .get(&n)
                .ok_or_else(|| err(s, "未定義の構造体です"))?
                .clone();
            if st.rest.is_none() && st.fields.len() != fields.len() {
                return Err(err(s, "全フィールドを一度ずつ指定してください"));
            }
            let mut values = if let Some(base) = &st.rest {
                let name = ident(base)?;
                let v = self.variable(&name, s)?;
                if v.shape != Shape::Record(n.clone()) {
                    return Err(err(s, "更新元には同じ構造体が必要です"));
                }
                let data = self.array(&name, s)?.clone();
                self.note(&name, None);
                data
            } else {
                vec![0; fields.len()]
            };
            let mut used = vec![false; fields.len()];
            for f in &st.fields {
                let syn::Member::Named(id) = &f.member else {
                    return Err(err(s, "名前が必要です"));
                };
                let i = fields
                    .iter()
                    .position(|a| id == a)
                    .ok_or_else(|| err(s, "不明なフィールドです"))?;
                if used[i] {
                    return Err(err(s, "フィールドが重複しています"));
                }
                used[i] = true;
                let hint = self.record_types[&n][i].map(scalars::IntType::name);
                values[i] = eval::int(
                    self.eval_with_hint(&f.expr, hint.as_deref())?,
                    f.expr.span(),
                )?;
            }
            return Ok((Value::Array(values), Shape::Record(n)));
        }
        if let Expr::Call(c) = e {
            if let Expr::Path(p) = &*c.func {
                let path = p
                    .path
                    .segments
                    .iter()
                    .map(|k| k.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");
                if c.args.len() == 1
                    && path.strip_prefix("std::collections::").unwrap_or(&path) == "BTreeSet::from"
                {
                    return self.set_from(&c.args[0], btree::width(&p.path)?);
                }
                if c.args.is_empty() {
                    match path.strip_prefix("std::collections::").unwrap_or(&path) {
                        "BinaryHeap::new" => return Ok((Value::Array(vec![]), Shape::Heap)),
                        "BTreeSet::new" => {
                            return Ok((
                                Value::Array(vec![]),
                                Shape::OrderedSet(btree::width(&p.path)?),
                            ))
                        }
                        "BTreeMap::new" => return Ok((Value::Array(vec![]), Shape::OrderedMap)),
                        "HashSet::new" => return Ok((Value::Array(vec![]), Shape::Set)),
                        "HashMap::new" => return Ok((Value::Array(vec![]), Shape::Map)),
                        "VecDeque::new" => {
                            let shape = deque::kind(&p.path)?;
                            let value = if matches!(shape, Shape::Vacant(_)) {
                                composite::group(Form::Queue, vec![])
                            } else {
                                Value::Array(vec![])
                            };
                            return Ok((value, shape));
                        }
                        _ => (),
                    }
                }
            }
        }
        if matches!(e,Expr::Path(p) if p.path.is_ident("None")) {
            return Ok((Value::Optional(None), Shape::Plain));
        }
        self.eval_shaped_with_hint(e, hint)
    }
    pub fn field(&self, f: &syn::ExprField) -> Result<(String, usize)> {
        let n = ident(&f.base)?;
        let s = f.span();
        if let (Shape::Tuple(len) | Shape::RefTuple(len), syn::Member::Unnamed(i)) =
            (&self.variable(&n, s)?.shape, &f.member)
        {
            if (i.index as usize) < *len {
                return Ok((n, i.index as usize));
            }
        }
        if let (Shape::Record(t), syn::Member::Named(id)) =
            (&self.variable(&n, s)?.shape, &f.member)
        {
            if let Some(i) = self.records[t].iter().position(|a| id == a) {
                return Ok((n, i));
            }
        }
        Err(err(s, "構造体のフィールドが見つかりません"))
    }
    pub(super) fn key_ref<'e>(&self, e: &'e Expr) -> Result<&'e Expr> {
        if let Expr::Reference(r) = e {
            return Ok(&r.expr);
        }
        if let Ok(n) = ident(e) {
            if self.reference_param(&n)
                || matches!(
                    self.variable(&n, e.span())?.shape,
                    Shape::Reference | Shape::DoubleRef | Shape::RefTuple(_)
                )
            {
                return Ok(e);
            }
        }
        Err(err(e.span(), "キーを &key の形で指定してください"))
    }
    pub fn map_key(&mut self, e: &Expr) -> Result<i128> {
        let key = self.key_ref(e)?;
        self.integer(key)
    }
    pub fn map_index(&self, name: &str, k: i128, s: Span) -> Result<Option<usize>> {
        Ok(self
            .array(name, s)?
            .as_chunks::<2>()
            .0
            .iter()
            .position(|pair| pair[0] == k)
            .map(|i| 2 * i + 1))
    }
    pub fn container_method(
        &mut self,
        m: &syn::ExprMethodCall,
        unwrap: bool,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let name = ident(&m.receiver)?;
        let shape = self.variable(&name, s)?.shape.clone();
        let args = &m.args;
        let op = m.method.to_string();
        let bad = || err(s, "未対応のメソッドまたは引数です");
        if matches!(
            op.as_str(),
            "is_empty" | "contains_key" | "len" | "push_front" | "insert" | "remove"
        ) {
            self.note(&name, None);
        }
        if op == "is_empty" && args.is_empty() && !unwrap && !matches!(shape, Shape::Record(_)) {
            let empty = match shape {
                // The initial zero offset is present even when there are no rows.
                Shape::Segments(_, offsets) => offsets.len() == 1,
                Shape::Pairs => {
                    let Value::Matrix { data, .. } = &self.variable(&name, s)?.value else {
                        return Err(bad());
                    };
                    data.is_empty()
                }
                _ => self.array(&name, s)?.is_empty(),
            };
            return Ok(Some(Value::Bool(empty)));
        }
        if op == "pop"
            && args.is_empty()
            && matches!(
                shape,
                Shape::Plain
                    | Shape::Reference
                    | Shape::Chars
                    | Shape::Bools
                    | Shape::TupleVec(_)
                    | Shape::Tuples
                    | Shape::Pairs
            )
        {
            return self.vec_pop(name, unwrap, s);
        }
        if shape == Shape::OrderedMap
            && args.is_empty()
            && matches!(op.as_str(), "pop_first" | "pop_last")
        {
            self.writable(&name, s)?;
            let len = self.array(&name, s)?.len();
            if len == 0 {
                return if unwrap {
                    Err(err(s, "空のマップです"))
                } else {
                    Ok(Some(Value::Optional(None)))
                };
            }
            let start = if op == "pop_first" { 0 } else { len - 2 };
            let pair = self.read_ordered_row(&name, start..start + 2, s)?;
            let payload = std::mem::take(&mut self.pending);
            let Value::Array(a) = &mut self.writable(&name, s)?.value else {
                unreachable!()
            };
            a.drain(start..start + 2);
            let value = Value::Array(a.clone());
            self.note(&name, None);
            self.emit(s, Action::VariableChanged { name, value })?;
            self.pending = payload;
            return Ok(Some(if unwrap {
                Value::Array(pair)
            } else {
                Value::SomeTuple(pair)
            }));
        }
        if matches!(
            shape,
            Shape::MinScalar
                | Shape::FirstReverse
                | Shape::MinChars
                | Shape::MinRefChars
                | Shape::MinPairs
        ) || (shape == Shape::Heap
            && op == "push"
            && args.first().is_some_and(priority::reverse_push))
        {
            return self.min_pairs(m, &name, unwrap);
        }
        if let Shape::OrderedSet(w) = shape {
            return self.set_method(m, &name, w, unwrap);
        }
        if matches!(shape, Shape::Heap | Shape::Set) {
            return self.extra_method(m, &name, shape, unwrap);
        }
        if matches!(shape, Shape::Map | Shape::RefKeyMap | Shape::OrderedMap) {
            if op == "len" && args.is_empty() {
                return Ok(Some(Value::Int((self.array(&name, s)?.len() / 2) as i128)));
            }
            if op == "insert" && args.len() == 2 && !unwrap {
                let key = self.typed_value(&args[0])?;
                let value = self.typed_value(&args[1])?;
                let (Value::Int(k), Value::Int(v)) = (&key, &value) else {
                    if !matches!(shape, Shape::Map | Shape::OrderedMap) {
                        return Err(bad());
                    }
                    self.start_composite(&name, Form::Map, vec![key, value], s)?;
                    return Ok(Some(Value::Optional(None)));
                };
                let (k, v) = (*k, *v);
                self.put_map(name, k, v, s)?;
                return Ok(None);
            }
            if args.len() != 1 {
                return Err(bad());
            }
            if shape == Shape::Map
                && self.array(&name, s)?.is_empty()
                && !unwrap
                && matches!(op.as_str(), "contains_key" | "get" | "remove")
            {
                let key = self.key_ref(&args[0])?;
                if op == "remove" {
                    self.writable(&name, s)?;
                }
                self.typed_value(key)?;
                return Ok(Some(if op == "get" || op == "remove" {
                    Value::Optional(None)
                } else {
                    Value::Bool(false)
                }));
            }
            let (key, address) = self.address_inputs(|vm| vm.map_key(&args[0]))?;
            let i = self.map_index(&name, key, s)?;
            if op == "contains_key" && !unwrap {
                return Ok(Some(Value::Bool(i.is_some())));
            }
            if op == "remove" {
                let Value::Array(a) = &mut self.writable(&name, s)?.value else {
                    return Err(bad());
                };
                if let Some(i) = i {
                    let removed = a[i];
                    a.drain(i - 1..=i);
                    let value = Value::Array(a.clone());
                    self.emit(s, Action::VariableChanged { name, value })?;
                    return Ok(unwrap.then_some(Value::Int(removed)));
                }
                if !unwrap {
                    return Ok(None);
                }
            }
            if op == "get" {
                if let Some(index) = i {
                    let value = self.array(&name, s)?[index];
                    self.emit_with_address(
                        s,
                        Action::ArrayRead { name, index, value },
                        Some(address),
                    )?;
                    return Ok(Some(if unwrap {
                        Value::Int(value)
                    } else {
                        Value::Optional(Some(value))
                    }));
                }
                if !unwrap {
                    return Ok(Some(Value::Optional(None)));
                }
            }
            return Err(err(
                s,
                "キーが存在しないか、get の結果に unwrap() が必要です",
            ));
        }
        if shape.is_deque() {
            if (op == "push_back" || op == "push_front") && args.len() == 1 && !unwrap {
                self.deque_push(name, &args[0], op == "push_front", s)?;
                return Ok(None);
            }
            if args.is_empty() && matches!(op.as_str(), "pop_front" | "pop_back" | "front" | "back")
            {
                let pop = op.starts_with("pop");
                if pop {
                    self.writable(&name, s)?;
                }
                if shape.tuple_width().is_some() {
                    return self.sequence_tuple_end(name, op.ends_with("front"), pop, unwrap, s);
                }
                let a = self.array(&name, s)?;
                if a.is_empty() {
                    return if unwrap {
                        Err(err(s, "空の VecDeque を取り出せません"))
                    } else {
                        Ok(None)
                    };
                }
                let index = if op.ends_with("front") {
                    0
                } else {
                    a.len() - 1
                };
                let value = a[index];
                if pop {
                    let Value::Array(a) = &mut self.writable(&name, s)?.value else {
                        return Err(bad());
                    };
                    a.remove(index);
                    self.emit(s, Action::ArrayRemove { name, index, value })?;
                } else {
                    self.emit(s, Action::ArrayRead { name, index, value })?;
                }
                return Ok(unwrap.then_some(Value::Int(value)));
            }
        }
        Err(bad())
    }
}
pub(super) fn queue_loop(w: &syn::ExprWhile) -> Option<(&syn::Pat, &syn::ExprMethodCall)> {
    let Expr::Let(cond) = &*w.cond else {
        return None;
    };
    let syn::Pat::TupleStruct(pat) = &*cond.pat else {
        return None;
    };
    let Expr::MethodCall(call) = &*cond.expr else {
        return None;
    };
    let supported = match call.method.to_string().as_str() {
        "pop_front" | "pop_back" | "pop_first" | "pop_last" | "pop" | "next" | "next_back" => {
            call.args.is_empty()
        }
        "get" | "remove" => call.args.len() == 1,
        _ => false,
    };
    if pat.path.is_ident("Some") && pat.elems.len() == 1 && supported {
        return Some((&pat.elems[0], call));
    }
    None
}
