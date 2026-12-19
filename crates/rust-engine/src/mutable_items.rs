use super::*;
impl Machine<'_> {
    pub(super) fn mutable_items(
        &mut self,
        source: &Expr,
        pattern: &Pat,
        body: &syn::Block,
        indexed: bool,
        closure: bool,
    ) -> Result<()> {
        let ty = self.number_type(source);
        let name = ident(source)?;
        let s = source.span();
        let var = self.writable(&name, s)?;
        let (len, rows) = match (&var.value, &var.shape) {
            (Value::Array(a), Shape::Plain | Shape::Reference | Shape::Bools | Shape::Chars) => {
                (a.len(), false)
            }
            (
                Value::Array(_),
                Shape::Segments(RowKind::Numbers | RowKind::Chars | RowKind::Bools, offsets),
            ) => (offsets.len() - 1, true),
            (Value::Matrix { data, cols }, Shape::Plain | Shape::Chars | Shape::Bools) => {
                (data.len() / cols, true)
            }
            _ => return Err(err(s, "iter_mut は配列または行列に対応しています")),
        };
        let owner = self
            .frames
            .iter()
            .rposition(|f| f.vars.contains_key(&name))
            .unwrap();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for i in 0..len {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let (range, value, kind) = if rows {
                (
                    self.row_bounds(&name, i, s)?.0,
                    self.read_segment(&name, i, s)?,
                    self.row_kind(&name, s)?,
                )
            } else {
                let x = self.iter_read(&name, i, s)?;
                let item = match self.variable(&name, s)?.shape {
                    Shape::Chars => eval::character(x, s)?,
                    Shape::Bools => Value::Bool(x != 0),
                    _ => Value::Int(x),
                };
                (i..i + 1, item, Shape::Reference)
            };
            self.frames[owner]
                .loans
                .entry(name.clone())
                .or_default()
                .push(true);
            let pat = self.start_item(pattern, indexed.then_some(i))?;
            let (item, _) = binding(pat)?;
            if let Some(ty) = ty {
                self.frames
                    .last_mut()
                    .unwrap()
                    .integer_types
                    .insert(item.clone(), ty);
            }
            if rows {
                self.frames
                    .last_mut()
                    .unwrap()
                    .reference_params
                    .insert(item.clone());
            }
            self.declare(
                item.clone(),
                Variable {
                    shape: kind,
                    value,
                    mutable: true,
                    fixed: rows,
                },
                pat.span(),
            )?;
            let declaration = self.events.len();
            let enclosing_guard = self.guard;
            let outer = if closure { self.returning.take() } else { None };
            self.scoped(body, None, false)?;
            if closure {
                self.check_control(s)?;
                if matches!(self.returning, Some((_, Some(_)))) {
                    return Err(err(s, "for_each は値を返せません"));
                }
                self.returning = outer;
                self.guard = enclosing_guard;
            }
            self.pending = Inputs::default();
            if rows {
                self.capture_row(&item)
            } else {
                self.note(&item, None)
            }
            let result = match &self.variable(&item, s)?.value {
                Value::Int(x) => vec![*x],
                Value::Character(c) => vec![*c as i128],
                Value::Bool(b) => vec![i128::from(*b)],
                Value::Array(a) if rows => a.clone(),
                _ => return Err(err(s, "iter_mut の要素型を変更できません")),
            };
            let origins = if rows {
                std::mem::take(&mut self.pending.cells)
            } else {
                vec![std::mem::take(&mut self.pending.inputs)]
            };
            self.leave_binding(body.brace_token.span.close())?;
            self.frames[owner].loans.get_mut(&name).unwrap().pop();
            if result.len() != range.len() {
                return Err(err(s, "行の長さは変更できません"));
            }
            for (j, (index, x)) in range.zip(result).enumerate() {
                let (Value::Array(a) | Value::Matrix { data: a, .. }) =
                    &mut self.writable(&name, s)?.value
                else {
                    return Err(err(s, "配列が必要です"));
                };
                let inputs = origins.get(j);
                if a[index] != x || inputs.is_some_and(|v| v.iter().any(|o| o.step > declaration)) {
                    a[index] = x;
                    self.pending = Inputs::default();
                    if let Some(src) = inputs {
                        self.pending.inputs.clone_from(src)
                    }
                    self.emit(
                        s,
                        Action::ArrayWrite {
                            name: name.clone(),
                            index,
                            value: Some(x),
                        },
                    )?;
                }
            }
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
}
