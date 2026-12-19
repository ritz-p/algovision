use super::*;
use composite::{group, inner, same_kind};
use syn::ExprMethodCall;

fn push_checked(items: &mut Vec<Value>, v: Value, front: bool, s: Span) -> Result<()> {
    if items.first().is_some_and(|x| !same_kind(x, &v)) {
        return Err(err(s, "要素型が一致しません"));
    }
    if front {
        items.insert(0, v)
    } else {
        items.push(v)
    }
    Ok(())
}

pub(super) fn put(
    items: &mut Vec<Value>,
    key: Value,
    value: Value,
    overwrite: bool,
    s: Span,
) -> Result<(usize, Option<Value>)> {
    if !items.is_empty() && (!same_kind(&items[0], &key) || !same_kind(&items[1], &value)) {
        return Err(err(s, "キーまたは値の型が一致しません"));
    }
    if let Some(i) = items
        .as_chunks::<2>()
        .0
        .iter()
        .position(|row| row[0] == key)
    {
        let index = 2 * i + 1;
        let previous = overwrite.then(|| std::mem::replace(&mut items[index], value));
        return Ok((index, previous));
    }
    items.push(key);
    items.push(value);
    Ok((items.len() - 1, None))
}
impl Machine<'_> {
    pub(super) fn composite_mut(&mut self, name: &str, s: Span) -> Result<&mut Composite> {
        match &mut self.writable(name, s)?.value {
            Value::Composite(c) => Ok(c),
            _ => Err(err(s, "複合値が必要です")),
        }
    }
    pub(super) fn composite_method(&mut self, m: &ExprMethodCall) -> Result<Option<Value>> {
        let s = m.span();
        let op = m.method.to_string();
        let bad = || err(s, "このコレクションでは使用できない操作です");
        if let Expr::MethodCall(entry) = &*m.receiver {
            if (op == "push" || op == "insert")
                && m.args.len() == 1
                && entry.method == "unwrap"
                && entry.args.is_empty()
            {
                if let Expr::MethodCall(get) = &*entry.receiver {
                    if get.method == "get_mut" && get.args.len() == 1 {
                        let name = ident(&get.receiver)?;
                        if self.is_composite(&name, s) {
                            let i = self.composite_index(&name, &get.args[0], s)?;
                            let v = self.typed_value(&m.args[0])?;
                            let c = self.composite_mut(&name, s)?;
                            if c.form != Form::Map {
                                return Err(bad());
                            }
                            let result = entry_change(&mut c.items[i], &op, v, s)?;
                            self.commit_composite(&name, s)?;
                            return Ok(Some(result));
                        }
                    }
                }
            }
            if (op == "push" || op == "insert")
                && m.args.len() == 1
                && (entry.method == "or_insert" || entry.method == "or_default")
            {
                let Expr::MethodCall(call) = &*entry.receiver else {
                    return Err(bad());
                };
                let name = ident(&call.receiver)?;
                if call.method != "entry"
                    || call.args.len() != 1
                    || !matches!(
                        self.variable(&name, s)?.shape,
                        Shape::Map
                            | Shape::OrderedMap
                            | Shape::NestedOrdered(_)
                            | Shape::RefKeyMap
                            | Shape::Composite
                            | Shape::Vacant(_)
                    )
                {
                    return Err(bad());
                }
                let key = self.typed_value(&call.args[0])?;
                let init = match (entry.method.to_string().as_str(), entry.args.len()) {
                    ("or_insert", 1) => self.typed_value(&entry.args[0])?,
                    ("or_default", 0) if op == "insert" => {
                        let map = self.variable(&name, s)?;
                        let default = match (&map.shape, &map.value) {
                            (Shape::Vacant(v) | Shape::NestedOrdered(Some(v)), _) => Some(&**v),
                            (_, Value::Composite(c)) => c.items.get(1),
                            _ => None,
                        };
                        let ordered =
                            matches!(default,Some(Value::Composite(v)) if v.form==Form::OrderedSet);
                        group(if ordered { Form::OrderedSet } else { Form::Set }, vec![])
                    }
                    ("or_default", 0) => Value::Array(vec![]),
                    _ => return Err(bad()),
                };
                let v = self.typed_value(&m.args[0])?;
                let init = if op == "push"
                    && !matches!(v, Value::Int(_))
                    && matches!(init,Value::Array(ref a) if a.is_empty())
                {
                    group(Form::Vector, vec![])
                } else {
                    init
                };
                if !self.is_composite(&name, s) {
                    self.start_composite(&name, Form::Map, vec![], s)?;
                }
                let c = self.composite_mut(&name, s)?;
                if c.form != Form::Map {
                    return Err(bad());
                }
                let (index, _) = put(&mut c.items, key, init, false, s)?;
                let result = entry_change(&mut c.items[index], &op, v, s)?;
                self.commit_composite(&name, s)?;
                return Ok(Some(result));
            }
        }
        let (name, index) = match &*m.receiver {
            Expr::Index(i) if !matches!(&*i.index, Expr::Range(_)) => {
                let Ok(n) = ident(&i.expr) else {
                    return Ok(None);
                };
                if !self.is_composite(&n, s)
                    || !matches!(
                        op.as_str(),
                        "insert"
                            | "remove"
                            | "get"
                            | "contains_key"
                            | "contains"
                            | "len"
                            | "is_empty"
                            | "push"
                            | "clone"
                    )
                {
                    return Ok(None);
                }
                let k = self.composite_index(&n, &i.index, s)?;
                (n, Some(k))
            }
            Expr::Path(_) => {
                let Ok(n) = ident(&m.receiver) else {
                    return Ok(None);
                };
                if !self.is_composite(&n, s) {
                    return Ok(None);
                }
                (n, None)
            }
            _ => return Ok(None),
        };
        if matches!(
            op.as_str(),
            "sort_by"
                | "sort_unstable_by"
                | "unwrap"
                | "is_some"
                | "is_none"
                | "unwrap_or"
                | "unwrap_or_default"
                | "or_insert"
        ) {
            return Ok(None);
        }
        self.note(&name, None);
        let mut args = m
            .args
            .iter()
            .map(|e| self.typed_value(inner(e)))
            .collect::<Result<Vec<_>>>()?;
        let var = self.variable(&name, s)?;
        if let (Shape::Vacant(default), "push_front" | "push_back", [v]) =
            (&var.shape, op.as_str(), args.as_slice())
        {
            if !same_kind(default, v) {
                return Err(err(s, "キューの要素型が一致しません"));
            }
        }
        if var.fixed && matches!(op.as_str(), "push" | "pop") && index.is_none() {
            return Err(bad());
        }
        let base = if let Some(i) = index {
            let Value::Composite(c) = &var.value else {
                return Err(bad());
            };
            c.items.get(i).ok_or_else(bad)?
        } else {
            &var.value
        };
        if op == "clone" && args.is_empty() {
            return Ok(Some(base.clone()));
        }
        if let Value::Text(t) = base {
            if op == "len" && args.is_empty() {
                return Ok(Some(Value::Int(t.len() as i128)));
            }
            if op == "is_empty" && args.is_empty() {
                return Ok(Some(Value::Bool(t.is_empty())));
            }
            return Err(bad());
        }
        if let Value::Array(a) = base {
            match (op.as_str(), args.as_slice()) {
                ("len", []) => return Ok(Some(Value::Int(a.len() as i128))),
                ("is_empty", []) => return Ok(Some(Value::Bool(a.is_empty()))),
                ("contains", [Value::Int(v)]) => return Ok(Some(Value::Bool(a.contains(v)))),
                ("push", [Value::Int(v)]) => {
                    let c = self.composite_mut(&name, s)?;
                    let Value::Array(a) = &mut c.items[index.ok_or_else(bad)?] else {
                        return Err(bad());
                    };
                    a.push(*v);
                    self.commit_composite(&name, s)?;
                    return Ok(Some(Value::Optional(None)));
                }
                _ => return Err(bad()),
            }
        }
        let Value::Composite(c) = base else {
            return Ok(None);
        };
        let len = if c.form == Form::Map {
            c.items.len() / 2
        } else {
            c.items.len()
        };
        match (op.as_str(), args.as_slice()) {
            ("len", []) => return Ok(Some(Value::Int(len as i128))),
            ("is_empty", []) => return Ok(Some(Value::Bool(len == 0))),
            ("front" | "back", []) if c.form == Form::Queue => {
                let value = if op == "front" {
                    c.items.first()
                } else {
                    c.items.last()
                };
                return Ok(Some(value.map_or(Value::Optional(None), |v| {
                    group(Form::Some, vec![v.clone()])
                })));
            }
            ("contains", [key]) => return Ok(Some(Value::Bool(c.items.contains(key)))),
            ("get", [Value::Int(i)]) if c.form == Form::Vector => {
                let index = usize::try_from(*i).map_err(|_| err(s, "負の添字は使用できません"))?;
                return Ok(Some(
                    c.items
                        .get(index)
                        .map(|v| group(Form::Some, vec![v.clone()]))
                        .unwrap_or(Value::Optional(None)),
                ));
            }
            ("first" | "last", []) if c.form == Form::Vector => {
                let v = if op == "last" {
                    c.items.last()
                } else {
                    c.items.first()
                };
                return Ok(Some(
                    v.map(|v| group(Form::Some, vec![v.clone()]))
                        .unwrap_or(Value::Optional(None)),
                ));
            }
            ("contains_key" | "get", [key]) if c.form == Form::Map => {
                let found = c.items.as_chunks::<2>().0.iter().find(|r| &r[0] == key);
                if op == "contains_key" {
                    return Ok(Some(Value::Bool(found.is_some())));
                }
                return Ok(Some(match found {
                    Some(pair) => group(Form::Some, vec![pair[1].clone()]),
                    None => Value::Optional(None),
                }));
            }
            _ => (),
        }
        let c = self.composite_mut(&name, s)?;
        let c = if let Some(i) = index {
            let Some(Value::Composite(child)) = c.items.get_mut(i) else {
                return Err(bad());
            };
            child
        } else {
            c
        };
        let items = &mut c.items;
        let mut result = Value::Optional(None);
        match (c.form, op.as_str(), args.len()) {
            (Form::OrderedSet, "insert", 1) => {
                let Value::Int(x) = args[0] else {
                    return Err(bad());
                };
                let p = items.partition_point(|v| matches!(v,Value::Int(n) if *n<x));
                let new = items.get(p) != Some(&args[0]);
                if new {
                    items.insert(p, Value::Int(x))
                }
                result = Value::Bool(new);
            }
            (Form::Set, "insert", 1) => {
                let key = args.remove(0);
                let new = !items.contains(&key);
                if new {
                    push_checked(items, key, false, s)?;
                }
                result = Value::Bool(new);
            }
            (Form::Set | Form::OrderedSet, "remove", 1) => {
                let found = items.iter().position(|v| v == &args[0]);
                if let Some(i) = found {
                    items.remove(i);
                }
                result = Value::Bool(found.is_some());
            }
            (Form::Map, "insert", 2) => {
                let k = args.remove(0);
                if let (_, Some(old)) = put(items, k, args.remove(0), true, s)? {
                    result = group(Form::Some, vec![old]);
                }
            }
            (Form::Map, "remove", 1) => {
                if let Some(i) = items
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .position(|p| p[0] == args[0])
                {
                    let v = items.remove(i * 2 + 1);
                    items.remove(i * 2);
                    result = group(Form::Some, vec![v]);
                }
            }
            (Form::Vector, "sort" | "sort_unstable", 0) => {
                // Empty payloads stay tagged, including after the first push.
                if items.iter().all(|v| matches!(v, Value::Character(_))) {
                    items.sort_by_key(|v| match v {
                        Value::Character(ch) => *ch,
                        _ => unreachable!(),
                    });
                } else if items.iter().all(|v| matches!(v, Value::Text(_))) {
                    items.sort_by(|a, b| match (a, b) {
                        (Value::Text(a), Value::Text(b)) => a.cmp(b),
                        _ => unreachable!(),
                    })
                } else if items.iter().all(|v| matches!(v, Value::Bool(_))) {
                    items.sort_by_key(|v| matches!(v, Value::Bool(true)));
                } else {
                    return Err(bad());
                }
            }
            (Form::Vector, "push", 1) | (Form::Queue, "push_back" | "push_front", 1) => {
                push_checked(items, args.remove(0), op == "push_front", s)?
            }
            (Form::Queue, "pop_back" | "pop_front", 0) | (Form::Vector, "pop", 0) => {
                if !items.is_empty() {
                    let i = if op == "pop_front" {
                        0
                    } else {
                        items.len() - 1
                    };
                    result = group(Form::Some, vec![items.remove(i)]);
                }
            }
            _ => return Err(bad()),
        }
        if index.is_none() {
            if items.is_empty() && matches!(&result,Value::Composite(o) if o.form==Form::Some) {
                let next = composite::vacant_shape(&result, &Shape::Composite);
                let shape = &mut self.writable(&name, s)?.shape;
                if let Shape::NestedOrdered(default) = shape {
                    if let Shape::Vacant(value) = next {
                        *default = Some(value);
                    }
                } else {
                    *shape = next;
                }
            } else if !items.is_empty()
                && matches!(self.variable(&name, s)?.shape, Shape::Vacant(_))
            {
                self.writable(&name, s)?.shape = Shape::Composite;
            }
        }
        self.commit_composite(&name, s)?;
        Ok(Some(result))
    }
}

fn entry_change(cell: &mut Value, op: &str, v: Value, s: Span) -> Result<Value> {
    if op == "push" && !matches!(v, Value::Int(_)) && matches!(cell,Value::Array(a) if a.is_empty())
    {
        *cell = group(Form::Vector, vec![])
    }
    match (cell, op, v) {
        (Value::Array(a), "push", Value::Int(x)) => a.push(x),
        (Value::Composite(c), "push", v) if c.form == Form::Vector => {
            push_checked(&mut c.items, v, false, s)?
        }
        (Value::Composite(c), "insert", v) if matches!(c.form, Form::Set | Form::OrderedSet) => {
            if c.items.contains(&v) {
                return Ok(Value::Bool(false));
            }
            if c.form == Form::OrderedSet {
                let Value::Int(x) = v else {
                    return Err(err(s, "整数の集合が必要です"));
                };
                let p = c
                    .items
                    .partition_point(|e| matches!(e,Value::Int(n) if *n<x));
                c.items.insert(p, v);
            } else {
                push_checked(&mut c.items, v, false, s)?
            }
            return Ok(Value::Bool(true));
        }
        _ => return Err(err(s, "マップの値の型が一致しません")),
    }
    Ok(Value::Optional(None))
}
