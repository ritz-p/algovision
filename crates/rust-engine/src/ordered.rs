use super::*;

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
                return Err(err(s, "マップは 512 件までです"));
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
            Shape::Map | Shape::OrderedMap
        ) {
            return Err(bad());
        }
        let key = self.integer(&entry.args[0])?;
        let init = match (m.method.to_string().as_str(), m.args.len()) {
            ("or_insert", 1) => self.integer(&m.args[0])?,
            ("or_default", 0) => 0,
            _ => return Err(bad()),
        };
        let index = match self.map_index(&name, key, s)? {
            Some(i) => i,
            None => self.put_map(name.clone(), key, init, s)?,
        };
        Ok((name, index))
    }
    pub(super) fn ordered_items(&mut self, e: &Expr) -> Result<Option<Vec<Vec<i128>>>> {
        let mut current = e;
        let mut reverse = false;
        let mut range = None;
        let mut projection = None;
        while let Expr::MethodCall(c) = current {
            match c.method.to_string().as_str() {
                "rev" if c.args.is_empty() => reverse = !reverse,
                "iter" | "into_iter" | "copied" if c.args.is_empty() => (),
                "keys" | "values" if c.args.is_empty() => {
                    projection = Some(usize::from(c.method == "values"))
                }
                "range" if c.args.len() == 1 => range = Some(&c.args[0]),
                _ => return Ok(None),
            }
            current = &c.receiver;
        }
        if let Expr::Reference(r) = current {
            current = &r.expr;
        }
        let Ok(name) = ident(current) else {
            return Ok(None);
        };
        let s = e.span();
        let shape = &self.variable(&name, s)?.shape;
        let width = match shape {
            Shape::OrderedMap | Shape::Map => 2,
            Shape::OrderedSet | Shape::Set => 1,
            _ => return Ok(None),
        };
        if projection.is_some() && width != 2
            || range.is_some() && matches!(shape, Shape::Map | Shape::Set)
        {
            return Err(err(s, "コレクションの種類を確認してください"));
        }
        let (mut lo, mut hi, mut inclusive) = (None, None, false);
        if let Some(r) = range {
            let Expr::Range(r) = r else {
                return Err(err(s, "範囲が必要です"));
            };
            lo = r.start.as_deref().map(|v| self.integer(v)).transpose()?;
            hi = r.end.as_deref().map(|v| self.integer(v)).transpose()?;
            inclusive = matches!(r.limits, syn::RangeLimits::Closed(_));
            if matches!((lo,hi),(Some(a),Some(b)) if a>b) {
                return Err(err(s, "範囲の始点が終点を超えています"));
            }
        }
        self.note(&name, None);
        let mut rows: Vec<_> = self
            .array(&name, s)?
            .chunks_exact(width)
            .filter(|r| {
                lo.is_none_or(|n| r[0] >= n)
                    && hi.is_none_or(|n| r[0] < n || inclusive && r[0] == n)
            })
            .map(|r| projection.map_or_else(|| r.to_vec(), |i| vec![r[i]]))
            .collect();
        if reverse {
            rows.reverse();
        }
        Ok(Some(rows))
    }
}
