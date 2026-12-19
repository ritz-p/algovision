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
            Shape::Map | Shape::OrderedMap | Shape::Composite | Shape::Vacant(_)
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
        let map = matches!(shape, Shape::OrderedMap | Shape::Map);
        let mut width = match shape {
            Shape::OrderedMap | Shape::Map => 2,
            Shape::OrderedSet(w) => *w,
            Shape::Set => 1,
            _ => return Ok(None),
        };
        if projection.is_some() && !map
            || range.is_some() && matches!(shape, Shape::Map | Shape::Set)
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
