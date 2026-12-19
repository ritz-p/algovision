use super::*;
use syn::ExprMethodCall;
impl Machine<'_> {
    pub(super) fn adapter_values(&mut self, source: &Expr) -> Result<(Vec<i128>, Shape)> {
        self.materialize(source, None)
    }
    fn materialize(
        &mut self,
        source: &Expr,
        sep: Option<(&Expr, &mut String)>,
    ) -> Result<(Vec<i128>, Shape)> {
        let mut adapters = Vec::new();
        let mut root = source;
        while let Expr::MethodCall(m) = root {
            if !matches!(m.method.to_string().as_str(), "unique" | "sorted" | "dedup")
                || !m.args.is_empty()
            {
                break;
            }
            adapters.push(m.method.to_string());
            root = &m.receiver;
        }
        let collect: Expr = syn::parse_quote_spanned!(source.span()=> #root.collect());
        let (v, kind) = match sep {
            Some((expr, out)) if !adapters.iter().any(|op| op == "sorted") => {
                let Expr::MethodCall(terminal) = &collect else {
                    unreachable!()
                };
                let mut kind = Shape::Plain;
                let v =
                    self.pipeline_loop(terminal, None, Some(&mut kind), None, Some((expr, out)))?;
                (v, kind)
            }
            Some((expr, out)) => {
                let result = self.eval_shaped(&collect)?;
                *out = self.text_value(expr)?;
                result
            }
            None => self.eval_shaped(&collect)?,
        };
        let Value::Array(data) = v else {
            return Err(err(source.span(), "一次元配列が必要です"));
        };
        if !matches!(
            kind,
            Shape::Plain | Shape::Chars | Shape::RefCharItems | Shape::RefItems
        ) {
            return Err(err(source.span(), "整数列または文字列が必要です"));
        }
        let mut indexed: Vec<_> = data.into_iter().enumerate().collect();
        for op in adapters.into_iter().rev() {
            match op.as_str() {
                "sorted" => indexed.sort_by_key(|p| p.1),
                "dedup" => indexed.dedup_by_key(|p| p.1),
                _ => {
                    let mut seen = std::collections::HashSet::new();
                    indexed.retain(|p| seen.insert(p.1))
                }
            }
        }
        let cells = std::mem::take(&mut self.pending.cells);
        self.pending.cells = indexed
            .iter()
            .filter_map(|(i, _)| cells.get(*i).cloned())
            .collect();
        Ok((indexed.into_iter().map(|p| p.1).collect(), kind))
    }
    pub(super) fn count_items(&mut self, m: &ExprMethodCall) -> Result<(Vec<i128>, Shape)> {
        let (data, kind) = self.adapter_values(&m.receiver)?;
        if kind.char_items() {
            return Err(err(m.span(), "counts は整数列に対応しています"));
        }
        let mut positions = HashMap::new();
        let mut pairs = vec![];
        for x in data {
            let i = *positions.entry(x).or_insert_with(|| {
                pairs.extend([x, 0]);
                pairs.len() - 1
            });
            pairs[i] += 1;
        }
        if pairs.len() > self.array_limit() {
            return Err(err(m.span(), "マップの上限を超えました"));
        }
        self.pending.cells.clear();
        Ok((
            pairs,
            if kind == Shape::RefItems {
                Shape::RefKeyMap
            } else {
                Shape::Map
            },
        ))
    }
    pub(super) fn adapters(
        &mut self,
        m: &ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        if m.method == "collect_vec" && m.args.is_empty() {
            let mut call = m.clone();
            call.method = syn::Ident::new("collect", s);
            return self
                .eval_into(&Expr::MethodCall(call), hint, shape)
                .map(Some);
        }
        if m.method == "counts" && m.args.is_empty() {
            let (data, kind) = self.count_items(m)?;
            if let Some(out) = shape {
                *out = kind
            }
            return Ok(Some(Value::Array(data)));
        }
        if matches!(m.method.to_string().as_str(), "lower_bound" | "upper_bound")
            && m.args.len() == 1
        {
            let (name, range) = if let Expr::Index(row) = &*m.receiver {
                let n = ident(&row.expr)?;
                let i = self.index(&row.index)?;
                let range = self.row_bounds(&n, i, s)?.0;
                (n, range)
            } else {
                let n = ident(&m.receiver)?;
                let len = self.array(&n, s)?.len();
                (n, 0..len)
            };
            let x = self.map_key(&m.args[0])?;
            let (mut lo, mut hi) = (range.start, range.end);
            while lo < hi {
                let mid = (lo + hi) / 2;
                let y = self.iter_read(&name, mid, s)?;
                if y < x || (m.method == "upper_bound" && y == x) {
                    lo = mid + 1
                } else {
                    hi = mid
                }
            }
            return Ok(Some(Value::Int((lo - range.start) as i128)));
        }
        let Expr::MethodCall(stage) = &*m.receiver else {
            return Ok(None);
        };
        if m.method == "count"
            && m.args.is_empty()
            && stage.method == "unique"
            && stage.args.is_empty()
            && matches!(&*stage.receiver,Expr::MethodCall(p) if p.method=="permutations")
        {
            return self.enumerate_rows(stage, None).map(Value::Int).map(Some);
        }
        if m.method == "join" && m.args.len() == 1 && stage.method == "map" {
            return self.pipeline(m, None, None).map(Some);
        }
        if m.method == "collect"
            && m.args.is_empty()
            && stage.method == "filter"
            && stage.args.len() == 1
        {
            if let (Expr::MethodCall(it), Expr::Closure(c)) = (&*stage.receiver, &stage.args[0]) {
                if it.method == "iter" && it.args.is_empty() && c.inputs.len() == 1 {
                    if let Ok(name) = ident(&it.receiver) {
                        let var = self.variable(&name, s)?;
                        let tuple = match (&var.shape, &var.value) {
                            (Shape::TupleVec(w) | Shape::RefTupleItems(w), Value::Array(a)) => {
                                Some((*w, a.len() / w))
                            }
                            (Shape::Pairs | Shape::Tuples, Value::Matrix { data, cols }) => {
                                Some((*cols, data.len() / cols))
                            }
                            _ => None,
                        };
                        if let Some((width, len)) = tuple {
                            let mut data = vec![];
                            let mut outer = std::mem::take(&mut self.pending);
                            for i in 0..len {
                                let row = if self.variable(&name, s)?.shape.tuple_width().is_some()
                                {
                                    self.sequence_tuple(&name, i, s)?
                                } else {
                                    self.tuple_row(&name, i, s)?
                                };
                                self.bind_elements(&c.inputs[0], &row, true, true)?;
                                let Value::Bool(ok) = self.eval(&c.body)? else {
                                    return Err(err(s, "filter には真偽値が必要です"));
                                };
                                self.emit(
                                    c.body.span(),
                                    Action::ConditionEvaluated { result: ok },
                                )?;
                                self.leave_binding(c.body.span())?;
                                if ok {
                                    data.extend(row)
                                }
                            }
                            self.note(&name, None);
                            let inputs = std::mem::take(&mut self.pending);
                            std::mem::swap(&mut self.pending, &mut outer);
                            self.merge_inputs(&inputs);
                            if let Some(dest) = shape {
                                *dest = Shape::RefTupleItems(width)
                            }
                            return Ok(Some(Value::Array(data)));
                        }
                    }
                }
            }
        }
        let chain = matches!(
            stage.method.to_string().as_str(),
            "sorted" | "unique" | "dedup"
        );
        if chain && m.args.is_empty() && (m.method == "count" || m.method == "collect") {
            let (data, kind) = self.adapter_values(&m.receiver)?;
            if m.method == "count" {
                return Ok(Some(Value::Int(data.len() as i128)));
            }
            if kind.char_items() {
                return self
                    .finish_characters(data, m, hint, shape, kind.borrowed_items())
                    .map(Some);
            }
            if let Some(dest) = shape {
                *dest = kind
            }
            return Ok(Some(Value::Array(data)));
        }
        if m.method == "join" && m.args.len() == 1 && stage.method != "iter" {
            let mut sep = String::new();
            let (data, kind) = self.materialize(&m.receiver, Some((&m.args[0], &mut sep)))?;
            let mut text = String::new();
            for (i, x) in data.into_iter().enumerate() {
                if i > 0 {
                    text.push_str(&sep)
                }
                if kind.char_items() {
                    text.push_str(&segments::text(&[x]))
                } else {
                    text.push_str(&x.to_string())
                }
                if text.len() > MAX_STDIN {
                    return Err(err(s, "連結結果が長すぎます"));
                }
            }
            self.pending.cells.clear();
            return Ok(Some(Value::Text(text)));
        }
        Ok(None)
    }
}
