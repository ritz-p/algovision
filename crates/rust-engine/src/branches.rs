use super::*;

impl Machine<'_> {
    pub(super) fn end_iteration(&mut self) -> bool {
        self.control.take() == Some(Control::Break) || self.returning.is_some()
    }
    pub(super) fn check_control(&self, s: Span) -> Result<()> {
        if self.control.is_some() {
            return Err(err(s, "ループの外で break / continue は使用できません"));
        }
        Ok(())
    }
    pub(super) fn variant_method(&mut self, m: &syn::ExprMethodCall) -> Result<Value> {
        let s = m.span();
        let op = m.method.to_string();
        if m.args.len() != usize::from(op == "unwrap_or") {
            return Err(err(s, "引数が正しくありません"));
        }
        let v = self.eval(&m.receiver)?;
        let value = match (v, op.as_str()) {
            (Value::Optional(x), "is_some") => return Ok(Value::Bool(x.is_some())),
            (Value::Optional(x), "is_none") => return Ok(Value::Bool(x.is_none())),
            (Value::Outcome(x), "is_ok") => return Ok(Value::Bool(x.is_ok())),
            (Value::Outcome(x), "is_err") => return Ok(Value::Bool(x.is_err())),
            (Value::Optional(x), "unwrap" | "unwrap_or") => x,
            (Value::Outcome(x), "unwrap" | "unwrap_or") => x.ok(),
            _ => return Err(err(s, "Option / Result のメソッドを確認してください")),
        };
        if let Some(arg) = m.args.first() {
            let default = self.integer(arg)?;
            return Ok(Value::Int(value.unwrap_or(default)));
        }
        value
            .map(Value::Int)
            .ok_or_else(|| err(s, "None / Err を unwrap できません"))
    }

    // None denotes a value context. Statement arms inherit the function's tail position.
    fn integer_pattern(&mut self, pat: &Pat, value: i64) -> Result<bool> {
        match pat {
            Pat::Lit(l) => Ok(self.integer(&Expr::Lit(l.clone()))? == value),
            Pat::Or(o) => {
                let mut matched = false;
                for p in &o.cases {
                    matched |= self.integer_pattern(p, value)?;
                }
                Ok(matched)
            }
            Pat::Range(r) => {
                if let Some(lo) = &r.start {
                    if value < self.integer(lo)? {
                        return Ok(false);
                    }
                }
                if let Some(hi) = &r.end {
                    let bound = self.integer(hi)?;
                    return Ok(if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                        value <= bound
                    } else {
                        value < bound
                    });
                }
                Ok(true)
            }
            _ => Err(err(pat.span(), "整数または範囲が必要です")),
        }
    }
    pub(super) fn choose(
        &mut self,
        m: &syn::ExprMatch,
        tail: Option<bool>,
    ) -> Result<Option<Value>> {
        let subject = self.eval(&m.expr)?;
        for arm in &m.arms {
            let s = arm.pat.span();
            if arm.guard.is_some() {
                return Err(err(s, "match のガード式は未対応です"));
            }
            let mut bind = None;
            let result = match (&arm.pat, &subject) {
                (Pat::Wild(_), _) => true,
                (p @ (Pat::Range(_) | Pat::Or(_)), Value::Int(x)) => self.integer_pattern(p, *x)?,
                (Pat::Lit(l), _) => self.eval(&Expr::Lit(l.clone()))? == subject,
                (Pat::Ident(id), Value::Optional(x)) if id.ident == "None" => x.is_none(),
                (Pat::TupleStruct(t), _) if t.elems.len() == 1 => {
                    let value = match &subject {
                        Value::Optional(x) if t.path.is_ident("Some") => *x,
                        Value::Outcome(x) if t.path.is_ident("Ok") => x.ok(),
                        Value::Outcome(x) if t.path.is_ident("Err") => x.err(),
                        _ => return Err(err(s, "値とパターンの型が異なります")),
                    };
                    if let Some(x) = value {
                        if !matches!(t.elems[0], Pat::Wild(_)) {
                            bind = Some((binding(&t.elems[0])?, x))
                        }
                    }
                    value.is_some()
                }
                _ => return Err(err(s, "未対応の match パターンです")),
            };
            self.emit(s, Action::ConditionEvaluated { result })?;
            if !result {
                continue;
            }
            let selected = self.events.len();
            let outer = self.guard.replace(selected);
            self.sequence += 1;
            let id = self.sequence;
            self.frames.push(Frame {
                id,
                ..Default::default()
            });
            let bound = bind.is_some();
            if let Some(((name, mutable), x)) = bind {
                self.declare(
                    name,
                    Variable {
                        value: Value::Int(x),
                        mutable,
                        fixed: false,
                        shape: Shape::Plain,
                    },
                    s,
                )?;
            }
            let value = if let Some(tail) = tail {
                self.statement(&arm.body, tail)?;
                None
            } else {
                let value = self.eval(&arm.body)?;
                // The consumer is emitted after the enclosing guard is restored.
                // Keep the arm decision on the result, including individual cells.
                let decision = Origin {
                    step: selected,
                    ..Default::default()
                };
                self.add_origin(decision);
                if matches!(value, Value::Array(_) | Value::Matrix { .. }) {
                    for cell in &mut self.pending.cells {
                        flow::add_input(cell, &mut self.pending.partial, decision);
                    }
                }
                Some(value)
            };
            self.frames.pop();
            if bound {
                self.emit(arm.body.span(), Action::ScopeExited)?;
                if let Some(event) = self.events.last_mut() {
                    event.scope = id
                }
            }
            if self.returning.is_none() {
                self.guard = outer
            }
            return Ok(value);
        }
        Err(err(m.span(), "一致する match の分岐がありません"))
    }
}
