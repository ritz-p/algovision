use super::*;
use std::{cmp::Reverse, collections::BinaryHeap};

fn reversed(e: &Expr) -> Option<&Expr> {
    let Expr::Call(c) = e else { return None };
    if c.args.len() == 1
        && matches!(&*c.func,Expr::Path(p) if matches!(input::path(&p.path).as_str(),"Reverse"|"std::cmp::Reverse"))
    {
        c.args.first()
    } else {
        None
    }
}
pub(super) fn reverse_push(e: &Expr) -> bool {
    reversed(e).is_some()
        || matches!(e,Expr::Tuple(t) if t.elems.first().and_then(reversed).is_some())
}
impl Machine<'_> {
    // Reverse on just the first component leaves ties in descending order.
    pub(super) fn min_pairs(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        unwrap: bool,
    ) -> Result<Option<Value>> {
        let s = m.span();
        self.note(name, None);
        let mut shape = self.variable(name, s)?.shape.clone();
        let bad = || err(s, "Reverse の引数とヒープの型を確認してください");
        let insert = match (m.method.to_string().as_str(), m.args.len()) {
            ("push", 1) if !unwrap => {
                let arg = &m.args[0];
                let (kind, pair) = if let Some(inner) = reversed(arg) {
                    if let Expr::Tuple(t) = inner {
                        if t.elems.len() != 2 {
                            return Err(bad());
                        }
                        let (kind, x) = match self.eval(&t.elems[0])? {
                            Value::Character(c) => (
                                if ident(&t.elems[0]).is_ok_and(|n| {
                                    self.variable(&n, s)
                                        .is_ok_and(|v| v.shape == Shape::Reference)
                                }) {
                                    Shape::MinRefChars
                                } else {
                                    Shape::MinChars
                                },
                                c as i128,
                            ),
                            Value::Int(i) => (Shape::MinPairs, i),
                            _ => return Err(bad()),
                        };
                        (kind, (x, self.integer(&t.elems[1])?))
                    } else {
                        (Shape::MinScalar, (self.integer(inner)?, 0))
                    }
                } else if let Expr::Tuple(t) = arg {
                    if t.elems.len() != 2 {
                        return Err(bad());
                    }
                    (
                        Shape::FirstReverse,
                        (
                            self.integer(reversed(&t.elems[0]).ok_or_else(bad)?)?,
                            self.integer(&t.elems[1])?,
                        ),
                    )
                } else {
                    return Err(bad());
                };
                if shape != kind && (shape != Shape::Heap || !self.array(name, s)?.is_empty()) {
                    return Err(bad());
                }
                shape = kind;
                Some(pair)
            }
            ("pop" | "peek", 0) => None,
            ("len", 0) => {
                return Ok(Some(Value::Int(
                    (self.array(name, s)?.len() / if shape == Shape::MinScalar { 1 } else { 2 })
                        as i128,
                )))
            }
            _ => return Err(bad()),
        };
        let width = if shape == Shape::MinScalar { 1 } else { 2 };
        let tie = |u: i128| if shape == Shape::FirstReverse { !u } else { u };
        let data = self.array(name, s)?;
        let mut heap = BinaryHeap::from(
            data.chunks_exact(width)
                .map(|r| (Reverse(r[0]), Reverse(tie(*r.get(1).unwrap_or(&0)))))
                .collect::<Vec<_>>(),
        );
        let result = if let Some((x, y)) = insert {
            if data.len() + width > MAX_ARRAY {
                return Err(err(s, "優先度付きキューの上限を超えました"));
            }
            heap.push((Reverse(x), Reverse(tie(y))));
            None
        } else {
            let item = if m.method == "peek" {
                heap.peek().copied()
            } else {
                heap.pop()
            };
            match item {
                None if unwrap => return Err(err(s, "空のヒープです")),
                None => Some(Value::Optional(None)),
                Some((Reverse(x), Reverse(y))) => {
                    let y = tie(y);
                    Some(match (&shape, unwrap) {
                        (Shape::MinScalar, true) => Value::Int(x),
                        (Shape::MinScalar, false) => Value::Optional(Some(x)),
                        (Shape::MinChars | Shape::MinRefChars, true) => composite::group(
                            Form::Tuple,
                            vec![eval::character(x, s)?, Value::Int(y)],
                        ),
                        (Shape::MinChars | Shape::MinRefChars, false) => composite::group(
                            Form::Some,
                            vec![composite::group(
                                Form::Tuple,
                                vec![eval::character(x, s)?, Value::Int(y)],
                            )],
                        ),
                        (_, true) => Value::Array(vec![x, y]),
                        (_, false) => Value::SomeTuple(vec![x, y]),
                    })
                }
            }
        };
        if m.method != "peek" {
            let mut cells = Vec::with_capacity(heap.len() * width);
            for (Reverse(x), Reverse(y)) in heap.into_vec() {
                cells.push(x);
                if width == 2 {
                    cells.push(tie(y))
                }
            }
            let var = self.writable(name, s)?;
            var.shape = shape;
            var.value = Value::Array(cells);
            let value = var.value.clone();
            self.emit(
                s,
                Action::VariableChanged {
                    name: name.into(),
                    value,
                },
            )?;
        }
        Ok(result)
    }
    pub(super) fn priority_loop(
        &mut self,
        w: &syn::ExprWhile,
        pat: &Pat,
        call: &syn::ExprMethodCall,
        name: &str,
    ) -> Result<()> {
        let s = w.span();
        let Pat::TupleStruct(t) = pat else {
            unreachable!()
        };
        if t.elems.len() != 1 || !matches!(t.elems.first(),Some(Pat::Tuple(p)) if p.elems.len()==2)
        {
            return Err(err(s, "Reverse((d,u)) の形で指定してください"));
        }
        if self.variable(name, s)?.shape == Shape::Heap && !self.array(name, s)?.is_empty() {
            return Err(err(s, "ペアの最小ヒープが必要です"));
        }
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        loop {
            self.pending = flow::expression(&w.cond);
            self.note(name, None);
            let result = !self.array(name, s)?.is_empty();
            self.emit(w.cond.span(), Action::ConditionEvaluated { result })?;
            if !result {
                break;
            }
            let outer = self.guard.replace(self.events.len());
            self.pending = Inputs::default();
            let item = self.min_pairs(call, name, true)?;
            self.emit(s, Action::LoopIteration)?;
            match item {
                Some(Value::Array(values)) => self.scoped(
                    &w.body,
                    Some((&t.elems[0], values[1], Some(values[0]))),
                    false,
                )?,
                Some(Value::Composite(pair)) => {
                    let borrowed = self.variable(name, s)?.shape == Shape::MinRefChars;
                    let Pat::Tuple(parts) = &t.elems[0] else {
                        unreachable!()
                    };
                    self.sequence += 1;
                    self.frames.push(Frame {
                        id: self.sequence,
                        ..Default::default()
                    });
                    for (i, (p, v)) in parts.elems.iter().zip(pair.items).enumerate() {
                        self.bind_composite(p, v, borrowed && i == 0, false)?
                    }
                    self.block(&w.body, false)?;
                    self.leave_binding(w.body.brace_token.span.close())?;
                }
                _ => return Err(err(s, "空のヒープです")),
            }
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
