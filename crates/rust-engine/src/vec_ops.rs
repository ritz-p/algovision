use super::*;
impl Machine<'_> {
    pub(super) fn vec_pop(&mut self, name: String, unwrap: bool, s: Span) -> Result<Option<Value>> {
        let v = self.writable(&name, s)?;
        if v.fixed {
            return Err(err(s, "pop は Vec 専用です"));
        }
        // Tuple literals start in a matrix. Switch to the flat tuple layout
        // before the first pop so reads, subsequent pushes and replay use
        // the same code as a vector constructed with push.
        if let (Shape::Tuples | Shape::Pairs, Value::Matrix { data, cols }) =
            (&v.shape, &mut v.value)
        {
            v.shape = Shape::TupleVec(*cols);
            v.value = Value::Array(std::mem::take(data));
        }
        if matches!(v.shape, Shape::TupleVec(_)) {
            if !unwrap && matches!(&v.value,Value::Array(a) if a.is_empty()) {
                return Ok(None);
            }
            let row = self.sequence_tuple_end(name, false, true, true, s);
            if unwrap {
                return row;
            }
            return row.map(|r| {
                r.map(|v| match v {
                    Value::Array(a) => Value::SomeTuple(a),
                    _ => v,
                })
            });
        }
        let chars = v.shape == Shape::Chars;
        let bools = v.shape == Shape::Bools;
        let Value::Array(data) = &mut v.value else {
            return Err(err(s, "Vec が必要です"));
        };
        let Some(x) = data.pop() else {
            return if unwrap {
                Err(err(s, "空の Vec です"))
            } else {
                Ok(None)
            };
        };
        let index = data.len();
        self.emit(
            s,
            Action::ArrayRemove {
                name,
                index,
                value: x,
            },
        )?;
        Ok(Some(if !unwrap {
            Value::Optional(Some(x))
        } else if bools {
            Value::Bool(x != 0)
        } else if chars {
            eval::character(x, s)?
        } else {
            Value::Int(x)
        }))
    }

    pub(super) fn vec_insert(&mut self, name: &str, m: &syn::ExprMethodCall) -> Result<()> {
        let s = m.span();
        let index = self.index(&m.args[0])?;
        let hint = self.element_hint(name, &m.args[1]);
        let item = self.eval_with_hint(&m.args[1], hint.as_deref())?;
        let limit = self.array_limit();
        let v = self.writable(name, s)?;
        if v.fixed {
            return Err(err(s, "insert は Vec 専用です"));
        }
        let Value::Array(data) = &mut v.value else {
            return Err(err(s, "Vec が必要です"));
        };
        let len = data.len();
        if index > len || len >= limit {
            return Err(err(s, "挿入位置または配列の上限を確認してください"));
        }
        if len == 0 && v.shape == Shape::Plain {
            v.shape = match item {
                Value::Character(_) => Shape::Chars,
                Value::Bool(_) => Shape::Bools,
                _ => Shape::Plain,
            };
        }
        let value = match (&v.shape, item) {
            (Shape::Plain | Shape::Reference, Value::Int(i)) => i,
            (Shape::Chars, Value::Character(c)) => c as i128,
            (Shape::Bools, Value::Bool(b)) => i128::from(b),
            _ => return Err(err(s, "挿入する型が異なります")),
        };
        data.push(value);
        self.emit(
            s,
            Action::ArrayWrite {
                name: name.into(),
                index: len,
                value: Some(value),
            },
        )?;
        // Reuse swap deltas so replay and cell origins shift together.
        for i in (index..len).rev() {
            let Value::Array(data) = &mut self.writable(name, s)?.value else {
                unreachable!()
            };
            data.swap(i, i + 1);
            self.emit(
                s,
                Action::ArraySwap {
                    name: name.into(),
                    left: i,
                    right: i + 1,
                },
            )?;
        }
        Ok(())
    }
}
