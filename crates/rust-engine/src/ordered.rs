use super::*;
use std::ops::Range;

// Keep the original flat indices through projection, range filtering and reversal.
// The caller reads just the cells it actually consumes.
pub(super) struct OrderedItems {
    pub name: String,
    pub rows: Vec<Range<usize>>,
    pub width: usize,
    pub borrowed: bool,
}

impl Machine<'_> {
    pub(super) fn put_map(
        &mut self,
        name: String,
        key: i128,
        value: i128,
        s: Span,
    ) -> Result<usize> {
        let old = self.map_index(&name, key, s)?;
        let var = self.writable(&name, s)?;
        let Value::Array(a) = &mut var.value else {
            return Err(err(s, "マップが必要です"));
        };
        let index = if let Some(index) = old {
            a[index] = value;
            index
        } else {
            if a.len() + 2 > MAX_ARRAY {
                return Err(err(s, "マップは 4,096 件までです"));
            }
            let at = if var.shape == Shape::OrderedMap {
                2 * a.as_chunks::<2>().0.partition_point(|p| p[0] < key)
            } else {
                a.len()
            };
            a.splice(at..at, [key, value]);
            at + 1
        };
        let value = Value::Array(a.clone());
        self.note(&name, None);
        self.emit(s, Action::VariableChanged { name, value })?;
        Ok(index)
    }

    pub(super) fn entry_slot(&mut self, m: &syn::ExprMethodCall) -> Result<(String, usize)> {
        let s = m.span();
        let bad = || {
            err(
                s,
                "entry(key).or_insert(value) または or_default() が必要です",
            )
        };
        let Expr::MethodCall(entry) = &*m.receiver else {
            return Err(bad());
        };
        if entry.method != "entry" || entry.args.len() != 1 {
            return Err(bad());
        }
        let name = ident(&entry.receiver)?;
        if !matches!(
            self.writable(&name, s)?.shape,
            Shape::Map | Shape::RefKeyMap | Shape::OrderedMap | Shape::Composite | Shape::Vacant(_)
        ) {
            return Err(bad());
        }
        let key = self.typed_value(&entry.args[0])?;
        let init = match (m.method.to_string().as_str(), m.args.len()) {
            ("or_insert", 1) => self.integer(&m.args[0])?,
            ("or_default", 0) => 0,
            _ => return Err(bad()),
        };
        if self.is_composite(&name, s) || !matches!(key, Value::Int(_)) {
            if !self.is_composite(&name, s) {
                if self.variable(&name, s)?.shape != Shape::Map {
                    return Err(bad());
                }
                self.start_composite(&name, Form::Map, vec![], s)?;
            }
            let c = self.composite_mut(&name, s)?;
            if c.form != Form::Map {
                return Err(bad());
            }
            let len = c.items.len();
            let (i, _) = composite_ops::put(&mut c.items, key, Value::Int(init), false, s)?;
            if len != c.items.len() {
                self.commit_composite(&name, s)?;
            }
            return Ok((name, i));
        }
        let key = eval::int(key, s)?;
        let index = match self.map_index(&name, key, s)? {
            Some(i) => i,
            None => self.put_map(name.clone(), key, init, s)?,
        };
        Ok((name, index))
    }
    pub(super) fn ordered_items(&mut self, e: &Expr) -> Result<Option<OrderedItems>> {
        let mut current = e;
        let mut reverse = false;
        let mut borrowed = false;
        let mut copied = false;
        let mut range = None;
        let mut projection = None;
        while let Expr::MethodCall(c) = current {
            match c.method.to_string().as_str() {
                "rev" if c.args.is_empty() => reverse = !reverse,
                "iter" if c.args.is_empty() => borrowed = true,
                "copied" | "cloned" if c.args.is_empty() => copied = true,
                "into_iter" if c.args.is_empty() => (),
                "keys" | "values" if c.args.is_empty() => {
                    projection = Some(usize::from(c.method == "values"))
                }
                "range" if c.args.len() == 1 => range = Some(&c.args[0]),
                _ => return Ok(None),
            }
            current = &c.receiver;
        }
        if let Expr::Reference(r) = current {
            borrowed = true;
            current = &r.expr;
        }
        let Ok(name) = ident(current) else {
            return Ok(None);
        };
        let s = e.span();
        let shape = &self.variable(&name, s)?.shape;
        let map = matches!(shape, Shape::OrderedMap | Shape::Map | Shape::RefKeyMap);
        let mut width = match shape {
            Shape::OrderedMap | Shape::Map | Shape::RefKeyMap => 2,
            Shape::OrderedSet(w) => *w,
            Shape::Set => 1,
            _ => return Ok(None),
        };
        if projection.is_some() && !map
            || range.is_some() && matches!(shape, Shape::Map | Shape::RefKeyMap | Shape::Set)
        {
            return Err(err(s, "コレクションの種類を確認してください"));
        }
        let mut key_width = if map { 1 } else { width };
        let (mut lo, mut hi, mut inclusive) = (None, None, false);
        if let Some(r) = range {
            let Expr::Range(r) = r else {
                return Err(err(s, "範囲が必要です"));
            };
            lo = r
                .start
                .as_deref()
                .map(|v| self.set_key(v, key_width))
                .transpose()?;
            if let Some(start) = &lo {
                key_width = start.len();
            }
            hi = r
                .end
                .as_deref()
                .map(|v| self.set_key(v, key_width))
                .transpose()?;
            inclusive = matches!(r.limits, syn::RangeLimits::Closed(_));
            if matches!((&lo,&hi),(Some(a),Some(b)) if a>b) {
                return Err(err(s, "範囲の始点が終点を超えています"));
            }
        }
        if width == 0 {
            if let Some(key) = lo.as_ref().or(hi.as_ref()) {
                width = key.len();
                key_width = width;
                self.infer_set_width(&name, width, s)?;
            } else {
                // An empty, still unconstrained set has no rows to read.
                width = 1;
            }
        }
        self.note(&name, None);
        let mut rows: Vec<_> = self
            .array(&name, s)?
            .chunks_exact(width)
            .enumerate()
            .filter(|(_, r)| {
                let key = &r[..key_width];
                lo.as_deref().is_none_or(|n| key >= n)
                    && hi
                        .as_deref()
                        .is_none_or(|n| key < n || inclusive && key == n)
            })
            .map(|(i, _)| {
                let start = i * width;
                match projection {
                    Some(k) => start + k..start + k + 1,
                    None => start..start + width,
                }
            })
            .collect();
        if reverse {
            rows.reverse();
        }
        Ok(Some(OrderedItems {
            name,
            rows,
            width: if projection.is_some() { 1 } else { width },
            borrowed: !copied && (borrowed || projection.is_some() || range.is_some()),
        }))
    }

    pub(super) fn read_ordered_row(
        &mut self,
        name: &str,
        range: Range<usize>,
        s: Span,
    ) -> Result<Vec<i128>> {
        let mut row = Vec::with_capacity(range.len());
        let mut cells = Vec::new();
        for index in range {
            row.push(self.iter_read(name, index, s)?);
            if self.profile.is_none() {
                cells.push(vec![Origin {
                    step: self.events.len(),
                    ..Default::default()
                }]);
            }
        }
        if row.len() > 1 {
            self.pending.cells = cells;
        }
        Ok(row)
    }
}

pub(super) struct Entry {
    name: String,
    scope: usize,
    key: i128,
    pub value: Value,
}
impl Machine<'_> {
    pub(super) fn mutable_entry(&mut self, e: &Expr) -> Result<Option<Entry>> {
        let Expr::MethodCall(m) = e else {
            return Ok(None);
        };
        let s = e.span();
        let (name, index) = if m.method == "or_insert" || m.method == "or_default" {
            let (n, i) = self.entry_slot(m)?;
            if self.is_composite(&n, s) {
                return Err(err(s, "整数キーのマップが必要です"));
            }
            (n, Some(i))
        } else if m.method == "get_mut" && m.args.len() == 1 {
            let n = ident(&m.receiver)?;
            if !matches!(
                self.variable(&n, s)?.shape,
                Shape::Map | Shape::RefKeyMap | Shape::OrderedMap
            ) {
                return Ok(None);
            }
            let k = self.map_key(&m.args[0])?;
            let i = self.map_index(&n, k, s)?;
            (n, i)
        } else if matches!(m.method.to_string().as_str(), "next" | "next_back") && m.args.is_empty()
        {
            let Expr::MethodCall(it) = &*m.receiver else {
                return Ok(None);
            };
            if it.method != "iter_mut" || !it.args.is_empty() {
                return Ok(None);
            }
            let n = ident(&it.receiver)?;
            if self.variable(&n, s)?.shape != Shape::OrderedMap {
                return Err(err(s, "BTreeMap が必要です"));
            }
            let len = self.array(&n, s)?.len();
            (
                n,
                if len == 0 {
                    None
                } else if m.method == "next" {
                    Some(1)
                } else {
                    Some(len - 1)
                },
            )
        } else {
            return Ok(None);
        };
        self.writable(&name, s)?;
        let scope = self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(&name))
            .unwrap()
            .id;
        self.note(&name, index);
        let (key, value) = if let Some(i) = index {
            let a = self.array(&name, s)?;
            (
                a[i - 1],
                if m.method != "next" && m.method != "next_back" {
                    Value::Optional(Some(a[i]))
                } else {
                    Value::SomeTuple(vec![a[i - 1], a[i]])
                },
            )
        } else {
            (0, Value::Optional(None))
        };
        Ok(Some(Entry {
            name,
            scope,
            key,
            value,
        }))
    }
    pub(super) fn bind_entry(&mut self, entry: &Entry, pat: &Pat, local: bool) -> Result<()> {
        let mut bind = |p: &Pat, x: i128, is_value: bool| -> Result<()> {
            let (p, reference) = match p {
                Pat::Reference(r) => (&*r.pat, false),
                _ => (p, true),
            };
            if matches!(p, Pat::Wild(_))
                || (!local && matches!(p, Pat::Lit(_) | Pat::Range(_) | Pat::Or(_)))
            {
                return Ok(());
            }
            let (name, mutable) = binding(p)?;
            let alias = is_value && reference;
            let var = Variable {
                value: Value::Int(x),
                shape: if reference {
                    Shape::Reference
                } else {
                    Shape::Plain
                },
                mutable: if reference { alias } else { mutable },
                fixed: false,
            };
            if local {
                self.bind_local(name.clone(), var, p.span())?
            } else {
                self.declare(name.clone(), var, p.span())?
            }
            if alias {
                self.frames
                    .last_mut()
                    .unwrap()
                    .entries
                    .insert(name, (entry.name.clone(), entry.key, entry.scope));
            }
            Ok(())
        };
        match (&entry.value, pat) {
            (Value::Optional(None), _) => Err(err(pat.span(), "None を unwrap できません")),
            (_, Pat::Wild(_)) => Ok(()),
            (Value::SomeTuple(row), Pat::Tuple(t)) if t.elems.len() == 2 => {
                bind(&t.elems[0], row[0], false)?;
                bind(&t.elems[1], row[1], true)
            }
            (Value::Optional(Some(x)), p) => bind(p, *x, true),
            _ => Err(err(pat.span(), "マップの要素とパターンが一致しません")),
        }
    }
    pub(super) fn move_entry(&mut self, pat: &Pat, e: &Expr, s: Span) -> Result<bool> {
        let Expr::Path(p) = e else { return Ok(false) };
        let Some(id) = p.path.get_ident() else {
            return Ok(false);
        };
        let source = id.to_string();
        let Some(frame) = self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(&source))
        else {
            return Ok(false);
        };
        let Some(entry) = frame.entries.get(&source).cloned() else {
            return Ok(false);
        };
        if matches!(pat, Pat::Wild(_)) {
            return Ok(true);
        }
        let scope = frame.id;
        let (name, _) = binding(pat)?;
        let value = self.variable(&source, s)?.clone();
        self.note(&source, None);
        self.pending.moved = Some((source.clone(), scope));
        self.frames[self.base..]
            .iter_mut()
            .find(|f| f.id == scope)
            .unwrap()
            .moved
            .insert(source);
        self.bind_local(name.clone(), value, s)?;
        self.frames.last_mut().unwrap().entries.insert(name, entry);
        Ok(true)
    }
    pub(super) fn update_entry(&mut self, n: &str, s: Span) -> Result<()> {
        let Some((name, key, owner)) = self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(n))
            .and_then(|f| f.entries.get(n))
            .cloned()
        else {
            return Ok(());
        };
        let Value::Int(value) = self.variable(n, s)?.value else {
            return Err(err(s, "整数が必要です"));
        };
        self.note(n, None);
        let missing = || err(s, "借用元の要素が見つかりません");
        let map = self.frames[self.base..]
            .iter_mut()
            .find(|f| f.id == owner)
            .and_then(|f| f.vars.get_mut(&name))
            .ok_or_else(missing)?;
        let Value::Array(a) = &mut map.value else {
            return Err(missing());
        };
        let pair = a
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .find(|p| p[0] == key)
            .ok_or_else(missing)?;
        pair[1] = value;
        let value = map.value.clone();
        self.entry_owner = Some(owner);
        let result = self.emit(s, Action::VariableChanged { name, value });
        self.entry_owner = None;
        result
    }
}

impl Machine<'_> {
    pub(super) fn numeric_bounds(&mut self, e: &Expr) -> Result<std::ops::RangeInclusive<i128>> {
        let Expr::Range(r) = e else {
            return Err(err(e.span(), "範囲が必要です"));
        };
        let start = r
            .start
            .as_deref()
            .map(|x| self.integer(x))
            .transpose()?
            .unwrap_or(i128::MIN);
        let mut end = r
            .end
            .as_deref()
            .map(|x| self.integer(x))
            .transpose()?
            .unwrap_or(i128::MAX);
        if start > end {
            return Err(err(e.span(), "範囲の始点が終点を超えています"));
        }
        if r.end.is_some() && matches!(r.limits, syn::RangeLimits::HalfOpen(_)) {
            let Some(last) = end.checked_sub(1) else {
                return Ok(std::ops::RangeInclusive::new(0, -1));
            };
            end = last
        }
        Ok(start..=end)
    }
    pub(super) fn projected_map(
        &mut self,
        m: &syn::ExprMethodCall,
        kind: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let cursor = m.method == "range";
        if !cursor {
            if m.method != "collect" || !m.args.is_empty() {
                return Ok(None);
            }
            let mut p = &*m.receiver;
            while let Expr::MethodCall(c) = p {
                if !matches!(c.method.to_string().as_str(), "cloned" | "copied" | "rev") {
                    break;
                }
                p = &c.receiver;
            }
            if !matches!(p,Expr::MethodCall(c) if c.method=="keys"||c.method=="values") {
                return Ok(None);
            }
        }
        if cursor && m.args.len() == 1 {
            if let Ok(name) = ident(&m.receiver) {
                if matches!(&self.variable(&name,m.span())?.value,Value::Composite(c) if c.form==Form::OrderedSet)
                {
                    let r = self.numeric_bounds(&m.args[0])?;
                    self.note(&name, None);
                    let Value::Composite(c) = &self.variable(&name, m.span())?.value else {
                        unreachable!()
                    };
                    if let Some(out) = kind {
                        *out = Shape::RangeCursor(1)
                    }
                    return Ok(Some(Value::Array(
                        c.items
                            .iter()
                            .filter_map(|v| {
                                if let Value::Int(x) = v {
                                    r.contains(x).then_some(*x)
                                } else {
                                    None
                                }
                            })
                            .collect(),
                    )));
                }
            }
        }
        let source = Expr::MethodCall(m.clone());
        let Some(items) = self.ordered_items(if cursor { &source } else { &m.receiver })? else {
            return Ok(None);
        };
        let mut cells = vec![];
        let mut sources = vec![];
        for index in items.rows.into_iter().flatten() {
            cells.push(self.iter_read(&items.name, index, m.span())?);
            if self.profile.is_none() {
                sources.push(vec![Origin {
                    step: self.events.len(),
                    ..Default::default()
                }]);
            }
        }
        self.pending.cells = sources;
        if let Some(out) = kind {
            *out = if cursor {
                Shape::RangeCursor(items.width)
            } else if items.borrowed {
                Shape::RefItems
            } else {
                Shape::Plain
            }
        }
        Ok(Some(Value::Array(cells)))
    }
    pub(super) fn range_step(
        &mut self,
        m: &syn::ExprMethodCall,
        kind: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        if !m.args.is_empty() || (m.method != "next" && m.method != "next_back") {
            return Ok(None);
        }
        let Ok(name) = ident(&m.receiver) else {
            return Ok(None);
        };
        let s = m.span();
        let Shape::RangeCursor(w) = self.variable(&name, s)?.shape else {
            return Ok(None);
        };
        if let Some(out) = kind {
            *out = if w == 1 {
                Shape::RefOption
            } else {
                Shape::RefTupleOption(w)
            }
        }
        self.note(&name, None);
        let Value::Array(a) = &mut self.writable(&name, s)?.value else {
            return Err(err(s, "範囲が必要です"));
        };
        if a.is_empty() {
            return Ok(Some(Value::Optional(None)));
        }
        let at = if m.method == "next" { 0 } else { a.len() - w };
        let row: Vec<_> = a.drain(at..at + w).collect();
        let value = Value::Array(a.clone());
        let mut result = std::mem::take(&mut self.pending);
        if self.profile.is_none() {
            self.capture_row(&name);
            if self.pending.cells.len() >= at + w {
                let removed: Vec<_> = self.pending.cells.drain(at..at + w).collect();
                for &origin in removed.iter().flatten() {
                    flow::add_input(&mut result.inputs, &mut result.partial, origin);
                }
                if w > 1 {
                    result.cells = removed;
                }
            }
        }
        self.emit(s, Action::VariableChanged { name, value })?;
        self.pending = result;
        Ok(Some(if w == 1 {
            Value::Optional(Some(row[0]))
        } else {
            Value::SomeTuple(row)
        }))
    }
    pub(super) fn range_loop(
        &mut self,
        w: &syn::ExprWhile,
        pat: &Pat,
        call: &syn::ExprMethodCall,
    ) -> Result<()> {
        let s = w.span();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        loop {
            self.pending = flow::expression(&w.cond);
            let row = self.range_step(call, None)?;
            self.note(&ident(&call.receiver)?, None);
            let result = !matches!(row, Some(Value::Optional(None)));
            self.emit(w.cond.span(), Action::ConditionEvaluated { result })?;
            if !result {
                break;
            }
            let outer = self.guard.replace(self.events.len());
            self.emit(s, Action::LoopIteration)?;
            let (pattern, borrowed) = match pat {
                Pat::Reference(r) if r.mutability.is_none() => (&*r.pat, false),
                p => (p, true),
            };
            match (row, pattern) {
                (Some(Value::SomeTuple(v)), Pat::Tuple(t)) => {
                    self.sequence += 1;
                    self.frames.push(Frame {
                        id: self.sequence,
                        ..Default::default()
                    });
                    self.unpack_items(t, &v, borrowed)?;
                }
                (Some(Value::SomeTuple(v)), p @ (Pat::Ident(_) | Pat::Wild(_))) => {
                    let width = v.len();
                    let kind = if borrowed {
                        Shape::RefTuple(width)
                    } else {
                        Shape::Tuple(width)
                    };
                    self.push_shaped_item(p, Value::Array(v), kind)?;
                }
                (Some(Value::Optional(Some(v))), p) => self.push_shaped_item(
                    p,
                    Value::Int(v),
                    if borrowed {
                        Shape::Reference
                    } else {
                        Shape::Plain
                    },
                )?,
                _ => return Err(err(s, "範囲の要素とパターンが一致しません")),
            }
            self.block(&w.body, false)?;
            self.leave_binding(s)?;
            if self.returning.is_none() {
                self.guard = outer;
            }
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
}
