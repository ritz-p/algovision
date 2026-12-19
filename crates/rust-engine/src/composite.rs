//! Compound values keep their Rust element types. Each mutation commits a
//! single snapshot, so playback cannot stop in the middle of a tuple or entry.
use super::*;

pub(super) fn group(form: Form, items: Vec<Value>) -> Value {
    Value::Composite(Composite { form, items })
}
pub(super) fn tuple(items: Vec<Value>, s: Span) -> Result<(Value, Shape)> {
    if items.is_empty()
        || items.len() > 64
        || !items.iter().all(|x| {
            matches!(
                x,
                Value::Int(_)
                    | Value::Character(_)
                    | Value::Bool(_)
                    | Value::Text(_)
                    | Value::Float(_)
                    | Value::Array(_)
                    | Value::Composite(_)
            )
        })
    {
        return Err(err(s, "このタプルの要素型または長さには対応していません"));
    }
    if items.iter().all(|x| matches!(x, Value::Int(_))) {
        let n = items.len();
        return Ok((
            Value::Array(
                items
                    .into_iter()
                    .map(|x| eval::int(x, s))
                    .collect::<Result<_>>()?,
            ),
            Shape::Tuple(n),
        ));
    }
    Ok((group(Form::Tuple, items), Shape::Composite))
}
pub(super) fn same_kind(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Optional(None), Value::Composite(c))
        | (Value::Composite(c), Value::Optional(None))
            if c.form == Form::Some =>
        {
            true
        }
        (Value::Array(a), Value::Composite(c)) | (Value::Composite(c), Value::Array(a))
            if a.is_empty() && c.form == Form::Vector =>
        {
            true
        }
        (Value::Composite(a), Value::Composite(b)) => {
            a.form == b.form
                && (a.form != Form::Tuple || a.items.len() == b.items.len())
                && a.items.iter().zip(&b.items).all(|(a, b)| same_kind(a, b))
        }
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}
// Store only a type's default, never a copy of the last payload. A drained
// collection and a missing Option otherwise contain no element type tags.
fn default_value(value: &Value) -> Option<Value> {
    Some(match value {
        Value::Int(_) => Value::Int(0),
        Value::Float(_) => Value::Float(0.0),
        Value::Bool(_) => Value::Bool(false),
        Value::Text(_) => Value::Text(String::new()),
        Value::Character(_) => Value::Character('\0'),
        Value::Array(_) => Value::Array(vec![]),
        Value::Optional(_) | Value::SomeTuple(_) => Value::Optional(None),
        Value::Composite(c) => match c.form {
            Form::Tuple => group(
                Form::Tuple,
                c.items.iter().map(default_value).collect::<Option<_>>()?,
            ),
            Form::Some => Value::Optional(None),
            form => group(form, vec![]),
        },
        _ => return None,
    })
}

pub(super) fn vacant_shape(v: &Value, shape: &Shape) -> Shape {
    if let Value::Composite(c) = v {
        let index = usize::from(c.form == Form::Map);
        if let Some(default) = c.items.get(index).and_then(default_value) {
            return Shape::Vacant(Box::new(default));
        }
    }
    match shape {
        Shape::Vacant(_) => shape.clone(),
        Shape::NestedOrdered(Some(default)) => Shape::Vacant(default.clone()),
        _ => Shape::Composite,
    }
}

pub(super) fn missing_option(var: &Variable) -> Shape {
    match vacant_shape(&var.value, &var.shape) {
        Shape::Vacant(v) if matches!(*v, Value::Character(_)) => Shape::CharOption,
        kind => kind,
    }
}

// Collection cells have no Shape slot. Keep the character on the payload.
pub(super) fn stored_char_option(value: Value, s: Span) -> Result<Value> {
    match value {
        Value::Optional(Some(code)) => Ok(group(Form::Some, vec![eval::character(code, s)?])),
        _ => Ok(value),
    }
}

pub(super) fn replacement(current: &Value, next: Value, shape: Shape, s: Span) -> Result<Value> {
    let shape = if matches!(shape, Shape::Vacant(_)) {
        Shape::Composite
    } else {
        shape
    };
    let mismatch = || err(s, "複合コレクションの種類または要素型が一致しません");
    // A missing entry has no payload from which to recover the element type.
    if matches!(current, Value::Optional(None)) {
        return match (&next, shape) {
            (Value::Optional(_), Shape::Plain) => Ok(next),
            (Value::Optional(None), Shape::Composite) => Ok(next),
            (Value::Composite(c), Shape::Composite) if c.form == Form::Some => Ok(next),
            _ => Err(mismatch()),
        };
    }
    let Value::Composite(old) = current else {
        return Err(mismatch());
    };
    if old.form == Form::Some
        && matches!(next, Value::Optional(None))
        && matches!(shape, Shape::Plain | Shape::Composite)
    {
        return Ok(next);
    }
    // Empty constructors have no element tags yet. Preserve the collection form.
    if matches!(&next,Value::Array(a) if a.is_empty())
        && matches!(
            (old.form, &shape),
            (Form::Vector, Shape::Plain)
                | (Form::Queue, Shape::EmptyDeque)
                | (Form::Map, Shape::Map | Shape::RefKeyMap)
                | (Form::Set, Shape::Set)
        )
    {
        return Ok(group(old.form, vec![]));
    }
    if shape == Shape::Composite && same_kind(current, &next) {
        Ok(next)
    } else {
        Err(mismatch())
    }
}
pub(super) fn cells(v: &Value) -> usize {
    match v {
        Value::Composite(c) => c.items.iter().map(cells).sum::<usize>().max(1),
        Value::Array(a) | Value::Matrix { data: a, .. } => a.len().max(1),
        Value::Text(t) => t.len().max(1),
        _ => 1,
    }
}
pub(super) fn item_kind(v: &Value) -> Shape {
    if matches!(v, Value::Composite(_)) {
        Shape::Composite
    } else {
        Shape::Plain
    }
}
pub(super) fn inner(e: &Expr) -> &Expr {
    if let Expr::Reference(r) = e {
        &r.expr
    } else {
        e
    }
}

pub(super) fn vector_cells(c: &Composite, expected: &Shape) -> Option<Vec<i128>> {
    if c.form != Form::Vector
        || !matches!(expected, Shape::Chars | Shape::SharedChars | Shape::Bools)
    {
        return None;
    }
    c.items
        .iter()
        .map(|item| match (expected, item) {
            (Shape::Chars | Shape::SharedChars, Value::Character(ch)) => Some(*ch as i128),
            (Shape::Bools, Value::Bool(b)) => Some(i128::from(*b)),
            _ => None,
        })
        .collect()
}
pub(super) fn normalize_item(value: Value, kind: &Shape) -> Value {
    match (value, kind) {
        (Value::Array(a), Shape::Tuple(_) | Shape::RefTuple(_)) => {
            group(Form::Tuple, a.into_iter().map(Value::Int).collect())
        }
        (Value::Array(a), Shape::Map | Shape::RefKeyMap) => {
            group(Form::Map, a.into_iter().map(Value::Int).collect())
        }
        (Value::Array(a), Shape::OrderedSet(0 | 1)) => {
            group(Form::OrderedSet, a.into_iter().map(Value::Int).collect())
        }
        (Value::Array(a), Shape::Set) => group(Form::Set, a.into_iter().map(Value::Int).collect()),
        (v, _) => v,
    }
}

impl Machine<'_> {
    pub(super) fn typed_value(&mut self, e: &Expr) -> Result<Value> {
        let (value, kind) = self.initializer(e)?;
        Self::nested_item(value, kind, e.span())
    }
    pub(super) fn nested_item(value: Value, kind: Shape, s: Span) -> Result<Value> {
        Ok(match (value, kind) {
            (v, Shape::CharOption) => stored_char_option(v, s)?,
            (Value::Array(a), Shape::Segments(k, offsets))
                if matches!(k, RowKind::Chars | RowKind::Numbers | RowKind::Bools) =>
            {
                let kind = match k {
                    RowKind::Chars => Shape::Chars,
                    RowKind::Bools => Shape::Bools,
                    _ => Shape::Plain,
                };
                group(
                    Form::Vector,
                    offsets
                        .windows(2)
                        .map(|w| {
                            Self::nested_item(Value::Array(a[w[0]..w[1]].to_vec()), kind.clone(), s)
                        })
                        .collect::<Result<_>>()?,
                )
            }
            (Value::Matrix { data, cols }, k @ (Shape::Plain | Shape::Chars | Shape::Bools)) => {
                group(
                    Form::Vector,
                    data.chunks(cols)
                        .map(|r| Self::nested_item(Value::Array(r.to_vec()), k.clone(), s))
                        .collect::<Result<_>>()?,
                )
            }
            // Nested values have no separate Shape field, so preserve their scalar tags here.
            (Value::Array(a), Shape::Chars) => group(
                Form::Vector,
                a.into_iter()
                    .map(|x| eval::character(x, s))
                    .collect::<Result<_>>()?,
            ),
            (Value::Array(a), Shape::Bools) => group(
                Form::Vector,
                a.into_iter().map(|x| Value::Bool(x != 0)).collect(),
            ),
            (v, kind) => normalize_item(v, &kind),
        })
    }
    pub(super) fn tuple_value(&mut self, t: &syn::ExprTuple) -> Result<(Value, Shape)> {
        self.tuple_with_widths(t, &[])
    }
    pub(super) fn local_tuple(
        &mut self,
        e: &Expr,
        types: Option<&[Option<scalars::IntType>]>,
    ) -> Result<(Value, Shape)> {
        match (e, types) {
            (Expr::Paren(p), _) => self.local_tuple(&p.expr, types),
            (Expr::Tuple(t), Some(types)) => self.tuple_with_widths(t, types),
            _ => self.initializer(e),
        }
    }
    fn tuple_with_widths(
        &mut self,
        t: &syn::ExprTuple,
        types: &[Option<scalars::IntType>],
    ) -> Result<(Value, Shape)> {
        let mut items = vec![];
        let mut cells = vec![];
        for (i, e) in t.elems.iter().enumerate() {
            let outer = std::mem::take(&mut self.pending);
            let hint = types.get(i).copied().flatten().map(scalars::IntType::name);
            let (value, kind) = self.initializer_with_hint(e, hint.as_deref())?;
            items.push(Self::nested_item(value, kind, e.span())?);
            let inputs = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&inputs);
            cells.push(inputs.inputs);
        }
        if cells.iter().any(|v| !v.is_empty()) {
            self.pending.cells = cells;
        }
        tuple(items, t.span())
    }
    pub(super) fn start_composite(
        &mut self,
        name: &str,
        form: Form,
        items: Vec<Value>,
        s: Span,
    ) -> Result<()> {
        let var = self.writable(name, s)?;
        if var.fixed || !matches!(&var.value,Value::Array(v) if v.is_empty()) {
            return Err(err(s, "異なる要素型は混在できません"));
        }
        var.shape = if var.shape == Shape::OrderedMap {
            Shape::NestedOrdered(None)
        } else {
            Shape::Composite
        };
        var.value = group(form, items);
        self.commit_composite(name, s)
    }
    pub(super) fn commit_composite(&mut self, name: &str, s: Span) -> Result<()> {
        if matches!(self.variable(name, s)?.shape, Shape::NestedOrdered(_)) {
            let c = self.composite_mut(name, s)?;
            let pairs = c.items.as_mut_slice().as_chunks_mut::<2>().0;
            if pairs.iter().any(|r| {
                !matches!(
                    r[0],
                    Value::Int(_) | Value::Array(_) | Value::Character(_) | Value::Text(_)
                )
            }) {
                return Err(err(s, "整数・文字・文字列・整数配列のキーが必要です"));
            }
            pairs.sort_by(|a, b| match (&a[0], &b[0]) {
                (Value::Int(x), Value::Int(y)) => x.cmp(y),
                (Value::Character(x), Value::Character(y)) => x.cmp(y),
                (Value::Text(x), Value::Text(y)) => x.cmp(y),
                (Value::Array(x), Value::Array(y)) => x.cmp(y),
                _ => std::cmp::Ordering::Equal,
            });
        }
        let value = &self.variable(name, s)?.value;
        if cells(value) > self.array_limit() || calls::cost(value) > self.budget {
            return Err(err(
                s,
                "複合コレクションの要素数または記録量が上限を超えました",
            ));
        }
        let value = value.clone();
        self.note(name, None);
        self.emit(
            s,
            Action::VariableChanged {
                name: name.into(),
                value,
            },
        )
    }
    pub(super) fn is_composite(&self, name: &str, s: Span) -> bool {
        self.variable(name, s)
            .is_ok_and(|v| matches!(v.value, Value::Composite(_)))
    }
    pub(super) fn composite_index(&mut self, name: &str, e: &Expr, s: Span) -> Result<usize> {
        if matches!(&self.variable(name,s)?.value,Value::Composite(c) if c.form==Form::Map) {
            let key = self.typed_value(inner(e))?;
            let Value::Composite(c) = &self.variable(name, s)?.value else {
                unreachable!()
            };
            return c
                .items
                .as_chunks::<2>()
                .0
                .iter()
                .position(|r| r[0] == key)
                .map(|i| i * 2 + 1)
                .ok_or_else(|| err(s, "キーが見つかりません"));
        }
        self.index(e)
    }
    pub(super) fn composite_read(&mut self, name: &str, i: usize, s: Span) -> Result<Value> {
        self.note(name, None);
        let Value::Composite(c) = &self.variable(name, s)?.value else {
            return Err(err(s, "複合値が必要です"));
        };
        c.items
            .get(i)
            .cloned()
            .ok_or_else(|| err(s, "コレクションの範囲外です"))
    }
    pub(super) fn bind_composite(
        &mut self,
        p: &Pat,
        v: Value,
        borrowed: bool,
        local: bool,
    ) -> Result<()> {
        match (p, v) {
            (Pat::Wild(_), _) => Ok(()),
            (Pat::Reference(r), v) => self.bind_composite(&r.pat, v, false, local),
            (Pat::Tuple(p), Value::Composite(c))
                if c.form == Form::Tuple && c.items.len() == p.elems.len() =>
            {
                let mut names = std::collections::HashSet::new();
                let inputs = self.pending.clone();
                for (i, (field, value)) in p.elems.iter().zip(c.items).enumerate() {
                    if let Pat::Ident(id) = field {
                        if !names.insert(id.ident.to_string()) {
                            return Err(err(field.span(), "同じ名前の束縛が複数あります"));
                        }
                    }
                    self.pending = inputs.clone();
                    if let Some(row) = inputs.cells.get(i) {
                        self.pending.inputs = row.clone();
                    }
                    self.bind_composite(field, value, borrowed, local)?;
                }
                Ok(())
            }
            (pat, value) => {
                let (name, mutable) = binding(pat)?;
                let (value, shape) = if borrowed {
                    (value, Shape::Reference)
                } else {
                    owned_item(value)
                };
                let var = Variable {
                    value,
                    shape,
                    mutable: mutable && !borrowed,
                    fixed: false,
                };
                if local {
                    self.bind_local(name, var, pat.span())
                } else {
                    self.declare(name, var, pat.span())
                }
            }
        }
    }
    pub(super) fn composite_loop(
        &mut self,
        f: &syn::ExprForLoop,
        source: &Expr,
        indexed: bool,
    ) -> Result<bool> {
        let mut cur = source;
        let mut bounds = None;
        let (mut rev, mut borrowed, mut copy, mut projection) = (false, false, false, None);
        while let Expr::MethodCall(m) = cur {
            if (m.method == "range_mut" || m.method == "range") && m.args.len() == 1 {
                let Ok(n) = ident(&m.receiver) else {
                    return Ok(false);
                };
                if !matches!(self.variable(&n, m.span())?.shape, Shape::NestedOrdered(_)) {
                    return Ok(false);
                }
                if m.method == "range_mut" {
                    self.writable(&n, m.span())?;
                }
                bounds = Some(self.numeric_bounds(&m.args[0])?);
                borrowed = true;
                cur = &m.receiver;
                break;
            }
            if !m.args.is_empty() {
                return Ok(false);
            }
            match m.method.to_string().as_str() {
                "rev" => rev = !rev,
                "iter" => borrowed = true,
                "into_iter" => (),
                "copied" | "cloned" => copy = true,
                "keys" | "values" => {
                    projection = Some(usize::from(m.method == "values"));
                    borrowed = true;
                }
                _ => return Ok(false),
            }
            cur = &m.receiver;
        }
        borrowed |= matches!(cur, Expr::Reference(_));
        let s = f.span();
        let (name, child) = if let Expr::Index(i) = inner(cur) {
            let Ok(n) = ident(&i.expr) else {
                return Ok(false);
            };
            if !self.is_composite(&n, s) {
                return Ok(false);
            }
            let k = self.composite_index(&n, &i.index, s)?;
            (n, Some(k))
        } else {
            let Ok(n) = ident(inner(cur)) else {
                return Ok(false);
            };
            (n, None)
        };
        let Value::Composite(c) = &self.variable(&name, s)?.value else {
            return Ok(false);
        };
        let c = if let Some(k) = child {
            match c.items.get(k) {
                Some(Value::Composite(row)) => row,
                _ => return Err(err(s, "反復可能な行が必要です")),
            }
        } else {
            c
        };
        let mut rows = match c.form {
            Form::Map => c
                .items
                .as_chunks::<2>()
                .0
                .iter()
                .filter(|pair| {
                    bounds
                        .as_ref()
                        .is_none_or(|r| matches!(pair[0],Value::Int(x) if r.contains(&x)))
                })
                .map(|pair| match projection {
                    Some(i) => pair[i].clone(),
                    None => group(Form::Tuple, pair.to_vec()),
                })
                .collect(),
            Form::Vector | Form::Queue | Form::Set | Form::OrderedSet if projection.is_none() => {
                c.items.clone()
            }
            _ => return Err(err(s, "反復できるコレクションが必要です")),
        };
        if rev {
            rows.reverse();
        }
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for (i, item) in rows.into_iter().enumerate() {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            self.note(&name, None);
            let pat = self.start_item(&f.pat, indexed.then_some(i))?;
            self.bind_composite(pat, item, borrowed && !copy, false)?;
            self.block(&f.body, false)?;
            self.leave_binding(f.body.brace_token.span.close())?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(true)
    }
}

pub(super) fn owned_item(v: Value) -> (Value, Shape) {
    if let Value::Composite(c) = &v {
        // An empty tagged vector has no evidence of its element type.
        // Keep it composite until an insertion supplies that information.
        if !c.items.is_empty() {
            if let Some(chars) = vector_cells(c, &Shape::Chars) {
                return (Value::Array(chars), Shape::Chars);
            }
        }
    }
    let shape = item_kind(&v);
    (v, shape)
}
