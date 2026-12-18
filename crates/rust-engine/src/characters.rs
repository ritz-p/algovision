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
        if let Expr::MethodCall(c) = cur {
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
            if self.variable(&name, s)?.shape != Shape::Chars {
                return Ok(None);
            }
            if let Expr::Index(i) = cur {
                if !matches!(&*i.index, Expr::Range(_)) {
                    let row = self.index(&i.index)?;
                    let Value::Array(mut values) = self.read_segment(&name, row, s)? else {
                        return Err(err(s, "文字の行が必要です"));
                    };
                    if reverse {
                        values.reverse();
                        self.pending.cells.reverse();
                    }
                    data = values;
                } else {
                    self.read_character_items(m, &name, &mut data)?;
                }
            } else {
                self.read_character_items(m, &name, &mut data)?;
            }
        }
        self.finish_characters(data, m, hint, shape)
    }
    fn read_character_items(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        data: &mut Vec<i128>,
    ) -> Result<()> {
        let s = m.span();
        let it = self.iteration(&m.receiver, true)?;
        let mut cells = vec![];
        for index in it.indices {
            data.push(self.iter_read(name, index, s)?);
            cells.push(std::mem::take(&mut self.pending.inputs));
        }
        self.pending.cells = cells;
        Ok(())
    }
    fn finish_characters(
        &mut self,
        data: Vec<i128>,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        if data.len() > self.array_limit() {
            return Err(err(s, "文字配列の上限を超えました"));
        }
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
        if string {
            for inputs in std::mem::take(&mut self.pending.cells) {
                for origin in inputs {
                    self.add_origin(origin);
                }
            }
            return Ok(Some(Value::Text(segments::text(&data))));
        }
        if let Some(dest) = shape {
            *dest = Shape::Chars;
        }
        Ok(Some(Value::Array(data)))
    }
}
