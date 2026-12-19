use super::*;
fn unparen(mut e: &Expr) -> &Expr {
    while let Expr::Paren(p) = e {
        e = &p.expr
    }
    e
}
impl Machine<'_> {
    pub(super) fn chars_range(
        &mut self,
        e: &Expr,
    ) -> Result<Option<Box<dyn Iterator<Item = char>>>> {
        let mut cur = unparen(e);
        let rev = matches!(cur,Expr::MethodCall(m) if m.method=="rev"&&m.args.is_empty());
        if let Expr::MethodCall(m) = cur {
            if rev {
                cur = unparen(&m.receiver)
            }
        }
        let Expr::Range(r) = cur else { return Ok(None) };
        let (Some(start), Some(end)) = (&r.start, &r.end) else {
            return Ok(None);
        };
        if !matches!(unparen(start),Expr::Lit(l) if matches!(l.lit,syn::Lit::Char(_)))
            && !matches!(unparen(start),Expr::Path(p) if matches!(self.constant(&p.path),Some(Value::Character(_))))
            && !ident(unparen(start)).is_ok_and(|n| {
                self.variable(&n, start.span())
                    .is_ok_and(|v| matches!(v.value, Value::Character(_)))
            })
        {
            return Ok(None);
        }
        let (Value::Character(a), Value::Character(b)) = (self.eval(start)?, self.eval(end)?)
        else {
            return Err(err(e.span(), "文字の範囲が必要です"));
        };
        let it: Box<dyn DoubleEndedIterator<Item = char>> =
            if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                Box::new(a..=b)
            } else {
                Box::new(a..b)
            };
        Ok(Some(if rev { Box::new(it.rev()) } else { it }))
    }
    pub(super) fn radix_call(
        &mut self,
        c: &syn::ExprCall,
        kind: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let Expr::Path(p) = &*c.func else {
            return Ok(None);
        };
        let path = input::path(&p.path);
        if path == "from_digit"
            && (self.functions.contains_key(&path)
                || self.callable_owner(&path, c.func.span()).is_some()
                || self.local_functions.resolve(&path, c.func.span()).is_some())
        {
            return Ok(None);
        }
        let digit = matches!(
            path.as_str(),
            "from_digit" | "char::from_digit" | "std::char::from_digit"
        );
        let target = path
            .strip_suffix("::from_str_radix")
            .and_then(scalars::IntType::named);
        if !digit && target.is_none() {
            return Ok(None);
        }
        let s = c.span();
        if c.args.len() != 2 {
            return Err(err(s, "値と基数が必要です"));
        }
        let a = match &c.args[0] {
            Expr::Reference(r) => &*r.expr,
            e => e,
        };
        let value = self.eval(a)?;
        let radix = self.integer(&c.args[1])?;
        if !(if digit { 0 } else { 2 }..=36).contains(&radix) {
            return Err(err(s, "基数の範囲外です"));
        }
        if digit {
            if let Some(out) = kind {
                *out = Shape::CharOption;
            }
            let d = eval::int(value, s)?;
            return Ok(Some(Value::Optional(
                u32::try_from(d)
                    .ok()
                    .and_then(|n| char::from_digit(n, radix as u32))
                    .map(|x| x as i128),
            )));
        }
        let Value::Text(t) = value else {
            return Err(err(s, "文字列が必要です"));
        };
        let (lo, hi) = target.unwrap().limits();
        let n = i128::from_str_radix(&t, radix as u32)
            .ok()
            .filter(|x| (lo..=hi).contains(x) && !(lo == 0 && t.starts_with('-')));
        Ok(Some(Value::Outcome(n.ok_or(0))))
    }
    pub(super) fn case_method(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        if m.method == "collect" && m.args.is_empty() {
            if let Some(it) = self.chars_range(&m.receiver)? {
                let a = it.take(self.array_limit() + 1).collect::<Vec<_>>();
                if a.len() > self.array_limit() {
                    return Err(err(m.span(), "文字列の要素数が上限を超えました"));
                }
                if Self::string_target(m, hint)? {
                    return Ok(Some(self.checked_text(a.into_iter().collect(), m.span())?));
                }
                if let Some(out) = shape {
                    *out = Shape::Chars;
                }
                return Ok(Some(Value::Array(
                    a.into_iter().map(|c| c as i128).collect(),
                )));
            }
        }
        if m.method == "unwrap_or_else" && m.args.len() == 1 {
            if let Expr::Closure(c) = &m.args[0] {
                if c.inputs.len() == 1
                    && matches!(&*m.receiver,Expr::MethodCall(call) if matches!(call.method.to_string().as_str(),"binary_search"|"binary_search_by"|"binary_search_by_key"))
                {
                    let Value::Outcome(result) = self.eval(&m.receiver)? else {
                        return Err(err(m.span(), "Result が必要です"));
                    };
                    let x = match result {
                        Ok(i) => Value::Int(i),
                        Err(i) => {
                            self.push_binding(&c.inputs[0], Value::Int(i))?;
                            let v = self.eval(&c.body)?;
                            self.leave_binding(c.span())?;
                            v
                        }
                    };
                    return Ok(Some(x));
                }
            }
        }
        Ok(None)
    }
}
