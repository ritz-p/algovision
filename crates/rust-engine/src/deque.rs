use super::*;
use syn::{GenericArgument, PathArguments, Type};

// An unannotated empty deque acquires its element kind on the first push.
// Keep it even after the last pop so a later push cannot change the type.
pub(super) fn kind(path: &syn::Path) -> Result<Shape> {
    let Some(seg) = path.segments.iter().find(|seg| seg.ident == "VecDeque") else {
        return Ok(Shape::EmptyDeque);
    };
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return Ok(Shape::EmptyDeque);
    };
    let integer = |ty: &Type| calls::integer_type(ty) || matches!(ty, Type::Infer(_));
    match args.args.first() {
        Some(GenericArgument::Type(Type::Infer(_))) => Ok(Shape::EmptyDeque),
        Some(GenericArgument::Type(t)) if integer(t) => Ok(Shape::Deque),
        Some(GenericArgument::Type(Type::Tuple(t)))
            if t.elems.len() == 2 && t.elems.iter().all(integer) =>
        {
            Ok(Shape::PairDeque)
        }
        _ => Err(err(
            seg.span(),
            "VecDeque は整数または整数2個のタプルに対応しています",
        )),
    }
}

impl Shape {
    pub(super) fn is_deque(&self) -> bool {
        matches!(self, Self::Deque | Self::EmptyDeque | Self::PairDeque)
    }
}
impl Machine<'_> {
    pub(super) fn deque_push(
        &mut self,
        name: String,
        expr: &Expr,
        front: bool,
        s: Span,
    ) -> Result<()> {
        self.writable(&name, s)?;
        let (value, kind) = self.initializer(expr)?;
        let var = self.writable(&name, s)?;
        let Value::Array(data) = &mut var.value else {
            unreachable!()
        };
        let mixed = || err(s, "VecDeque に整数とペアを混在できません");
        match (value, kind) {
            (Value::Int(num), Shape::Plain | Shape::Reference) => {
                if var.shape == Shape::PairDeque {
                    return Err(mixed());
                }
                if data.len() >= MAX_ARRAY {
                    return Err(err(s, "キューは 1,024 要素までです"));
                }
                var.shape = Shape::Deque;
                if !front {
                    let index = data.len();
                    data.push(num);
                    return self.emit(
                        s,
                        Action::ArrayWrite {
                            name,
                            index,
                            value: Some(num),
                        },
                    );
                }
                data.insert(0, num);
            }
            (Value::Array(pair), Shape::Tuple(2)) if pair.len() == 2 => {
                if var.shape == Shape::Deque {
                    return Err(mixed());
                }
                if data.len() + 2 > MAX_ARRAY {
                    return Err(err(s, "整数ペアのキューは 512 組までです"));
                }
                var.shape = Shape::PairDeque;
                if front {
                    data.splice(..0, pair);
                } else {
                    data.extend(pair)
                }
            }
            _ => {
                return Err(err(
                    expr.span(),
                    "VecDeque には整数または整数2個のタプルが必要です",
                ))
            }
        }
        // Both coordinates change in one event, so no checkpoint contains half a pair.
        let value = Value::Array(data.clone());
        self.note(&name, None);
        self.emit(s, Action::VariableChanged { name, value })
    }

    pub(super) fn deque_pair(&mut self, name: &str, row: usize, s: Span) -> Result<Vec<i64>> {
        if row >= self.array(name, s)?.len() / 2 {
            return Err(err(s, "キューの添字が範囲外です"));
        }
        let mut values = Vec::with_capacity(2);
        let mut cells = Vec::with_capacity(2);
        for i in [2 * row, 2 * row + 1] {
            values.push(self.iter_read(name, i, s)?);
            cells.push(vec![Origin {
                step: self.events.len(),
                ..Default::default()
            }]);
        }
        self.pending.cells = cells;
        Ok(values)
    }

    pub(super) fn deque_pair_end(
        &mut self,
        name: String,
        front: bool,
        pop: bool,
        unwrap: bool,
        s: Span,
    ) -> Result<Option<Value>> {
        let len = self.array(&name, s)?.len() / 2;
        if len == 0 {
            return if unwrap {
                Err(err(s, "空の VecDeque を取り出せません"))
            } else {
                Ok(None)
            };
        }
        let row = if front { 0 } else { len - 1 };
        let pair = self.deque_pair(&name, row, s)?;
        if pop {
            let Value::Array(data) = &mut self.writable(&name, s)?.value else {
                unreachable!()
            };
            data.drain(row * 2..row * 2 + 2);
            let value = Value::Array(data.clone());
            let outer = std::mem::take(&mut self.pending);
            self.note(&name, None);
            self.emit(s, Action::VariableChanged { name, value })?;
            self.pending = outer;
        }
        Ok(unwrap.then_some(Value::Array(pair)))
    }

    pub(super) fn pair_body(
        &mut self,
        pat: &Pat,
        values: Vec<i64>,
        body: &syn::Block,
    ) -> Result<()> {
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        let pat = if let Pat::Reference(p) = pat {
            &*p.pat
        } else {
            pat
        };
        match pat {
            Pat::Tuple(t) => self.unpack(t, &values)?,
            Pat::Wild(_) => (),
            _ => {
                let (name, mutable) = binding(pat)?;
                self.declare(
                    name,
                    Variable {
                        shape: Shape::Tuple(2),
                        value: Value::Array(values),
                        mutable,
                        fixed: false,
                    },
                    pat.span(),
                )?;
            }
        }
        self.block(body, false)?;
        self.leave_binding(body.brace_token.span.close())
    }
}
