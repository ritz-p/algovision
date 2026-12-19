use super::*;

impl Machine<'_> {
    // Keep chars distinct from the numeric cells used for trace serialization.
    pub(super) fn character_method(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        match m.method.to_string().as_str() {
            "nth" if m.args.len() == 1 => {
                if let Expr::MethodCall(c) = &*m.receiver {
                    if c.method == "chars" {
                        let text = self.chars(c)?;
                        let index = self.index(&m.args[0])?;
                        if let Some(dest) = shape {
                            *dest = Shape::CharOption;
                        }
                        return Ok(Some(Value::Optional(
                            text.chars().nth(index).map(|c| c as i128),
                        )));
                    }
                }
            }
            "to_digit" if m.args.len() == 1 => {
                let Value::Character(ch) = self.eval(&m.receiver)? else {
                    return Err(err(s, "文字が必要です"));
                };
                let radix = self.index(&m.args[0])?;
                if !(2..=36).contains(&radix) {
                    return Err(err(s, "基数は 2〜36 です"));
                }
                return Ok(Some(Value::Optional(
                    ch.to_digit(radix as u32).map(i128::from),
                )));
            }
            "len"
                if m.args.is_empty()
                    && matches!(&*m.receiver,Expr::MethodCall(c) if c.method=="to_string") =>
            {
                return Ok(Some(
                    Value::Int(self.text_value(&m.receiver)?.len() as i128),
                ));
            }
            "collect" if m.args.is_empty() => return self.collect_characters(m, hint, shape),
            _ => (),
        }
        Ok(None)
    }

    pub(super) fn string_target(m: &syn::ExprMethodCall, hint: Option<&str>) -> Result<bool> {
        let s = m.span();
        let string = if let Some(args) = &m.turbofish {
            match args.args.first() {
                Some(syn::GenericArgument::Type(syn::Type::Path(t)))
                    if t.path.is_ident("String") =>
                {
                    true
                }
                Some(syn::GenericArgument::Type(t)) if eval::char_vec_type(t) => false,
                _ => {
                    return Err(err(
                        s,
                        "文字の収集先には String または Vec<char> を指定してください",
                    ))
                }
            }
        } else {
            hint == Some("String")
        };
        Ok(string)
    }
    pub(super) fn checked_text(&self, text: String, s: Span) -> Result<Value> {
        let limit = if self.profile.is_some() {
            1024 * 1024
        } else {
            MAX_STDIN
        };
        if text.len() > limit {
            return Err(err(s, "文字列の上限を超えました"));
        }
        Ok(Value::Text(text))
    }
    fn collect_characters(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let mut cur = &*m.receiver;
        let mut reverse = false;
        while let Expr::MethodCall(c) = cur {
            if c.method == "rev" && c.args.is_empty() {
                reverse = !reverse;
            } else if !matches!(
                c.method.to_string().as_str(),
                "iter" | "into_iter" | "cloned" | "copied" | "take" | "skip" | "step_by"
            ) {
                break;
            }
            cur = &c.receiver;
        }
        let mut data = vec![];
        let mut borrowed = false;
        if let Expr::MethodCall(c) = cur {
            if c.method == "to_owned"
                && c.args.is_empty()
                && matches!(&*c.receiver,Expr::MethodCall(split) if split.method=="split_off")
                && matches!(&*m.receiver,Expr::MethodCall(it) if it.method=="into_iter"&&it.args.is_empty()&&std::ptr::eq(&*it.receiver,cur))
            {
                let (value, kind) = self.eval_shaped(&c.receiver)?;
                if let (Value::Array(cells), Shape::Chars) = (value, kind) {
                    return self
                        .finish_characters(cells, m, hint, shape, false)
                        .map(Some);
                }
                return Err(err(s, "文字配列が必要です"));
            }

            if c.method != "chars" {
                return Ok(None);
            }
            let mut iter = &*m.receiver;
            while let Expr::MethodCall(t) = iter {
                if t.method == "chars" {
                    break;
                }
                if t.method != "rev" || !t.args.is_empty() {
                    return Ok(None);
                }
                iter = &t.receiver;
            }
            let text = self.chars(c)?;
            if Self::string_target(m, hint)? {
                // Reversal preserves UTF-8 byte length. No array of integer cells is needed.
                return self
                    .checked_text(
                        if reverse {
                            text.chars().rev().collect()
                        } else {
                            text
                        },
                        s,
                    )
                    .map(Some);
            }
            data.extend(text.chars().take(self.array_limit() + 1).map(|c| c as i128));
            if reverse {
                data.reverse();
            }
        } else {
            let base = if let Expr::Index(i) = cur {
                &*i.expr
            } else {
                cur
            };
            let Ok(name) = ident(base) else {
                return Ok(None);
            };
            if self.row_kind(&name, s)? != Shape::Chars {
                return Ok(None);
            }
            borrowed = self.read_character_items(m, &name, &mut data)?;
        }
        self.finish_characters(data, m, hint, shape, borrowed)
            .map(Some)
    }
    fn read_character_items(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        data: &mut Vec<i128>,
    ) -> Result<bool> {
        let s = m.span();
        let it = self.iteration(&m.receiver, true)?;
        let mut cells = vec![];
        for index in it.indices {
            data.push(self.iter_read(name, index, s)?);
            cells.push(std::mem::take(&mut self.pending.inputs));
        }
        self.pending.cells = cells;
        Ok(it.borrowed)
    }
    pub(super) fn finish_characters(
        &mut self,
        data: Vec<i128>,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
        borrowed: bool,
    ) -> Result<Value> {
        let s = m.span();
        let string = Self::string_target(m, hint)?;
        if string {
            for inputs in std::mem::take(&mut self.pending.cells) {
                for origin in inputs {
                    self.add_origin(origin);
                }
            }
            return self.checked_text(segments::text(&data), s);
        }
        if data.len() > self.array_limit() {
            return Err(err(s, "文字配列の上限を超えました"));
        }
        if let Some(dest) = shape {
            *dest = if borrowed {
                Shape::RefCharItems
            } else {
                Shape::Chars
            };
        }
        Ok(Value::Array(data))
    }
}
