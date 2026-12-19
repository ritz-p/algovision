use super::*;
use syn::{GenericArgument, PathArguments, Type};

#[derive(Clone, Copy)]
pub(super) enum TupleItem {
    Owned,
    Borrowed,
    // Map iterators yield (&K, &V), whereas a set iterator yields &(K1, K2).
    MapEntry,
    // A consumed counts() map can yield (&K, usize).
    Counts {
        borrowed: [bool; 2],
        widths: [Option<scalars::IntType>; 2],
    },
}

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
    let scalar = |ty: &Type| {
        integer(ty)
            || match ty {
                Type::Path(p) => ["String", "char", "f64", "bool"]
                    .iter()
                    .any(|name| p.path.is_ident(*name)),
                _ => false,
            }
    };
    match args.args.first() {
        Some(GenericArgument::Type(Type::Infer(_))) => Ok(Shape::EmptyDeque),
        Some(GenericArgument::Type(Type::Path(p))) if p.path.is_ident("String") => Ok(Shape::Vacant(Box::new(Value::Text(String::new())))),
        Some(GenericArgument::Type(Type::Path(p))) if eval::explicit_char_vec(&p.path) => Ok(Shape::Vacant(Box::new(composite::group(Form::Vector,vec![])))),
        Some(GenericArgument::Type(t)) if integer(t) => Ok(Shape::Deque),
        Some(GenericArgument::Type(Type::Tuple(t)))
            if (2..=4).contains(&t.elems.len()) && t.elems.iter().all(integer) =>
        {
            Ok(Shape::TupleDeque(t.elems.len()))
        }
        Some(GenericArgument::Type(Type::Tuple(t))) if (2..=4).contains(&t.elems.len()) && t.elems.iter().all(scalar) => Ok(Shape::EmptyDeque),
        _ => Err(err(
            seg.span(),
            "VecDeque は整数・文字列・文字配列または2～4個の整数・文字・文字列・真偽値・f64 を含むタプルに対応しています",
        )),
    }
}

impl Shape {
    pub(super) fn tuple_width(&self) -> Option<usize> {
        match self {
            Self::TupleDeque(w) | Self::TupleVec(w) | Self::RefTupleItems(w) => Some(*w),
            _ => None,
        }
    }
    pub(super) fn sequence_tag(&self) -> Option<&'static str> {
        match self {
            Self::TupleDeque(2) => Some("dequePairs"),
            Self::TupleDeque(3) => Some("dequeTriples"),
            Self::TupleDeque(4) => Some("dequeQuads"),
            Self::TupleVec(2) | Self::RefTupleItems(2) => Some("vecPairs"),
            Self::TupleVec(3) | Self::RefTupleItems(3) => Some("vecTriples"),
            Self::TupleVec(4) | Self::RefTupleItems(4) => Some("vecQuads"),
            _ => None,
        }
    }
    pub(super) fn is_deque(&self) -> bool {
        matches!(self, Self::Deque | Self::EmptyDeque | Self::TupleDeque(_))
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
        let hint = self.element_hint(&name, expr);
        let (value, kind) = self.initializer_with_hint(expr, hint.as_deref())?;
        if kind == Shape::Chars && self.variable(&name, s)?.shape == Shape::EmptyDeque {
            if let Value::Array(a) = value {
                let items = a
                    .into_iter()
                    .map(|v| eval::character(v, s))
                    .collect::<Result<_>>()?;
                return self.start_composite(
                    &name,
                    Form::Queue,
                    vec![composite::group(Form::Vector, items)],
                    s,
                );
            }
        }
        if (matches!(&value,Value::Composite(c) if c.form==Form::Tuple)
            || matches!(value, Value::Text(_)))
            && self.variable(&name, s)?.shape == Shape::EmptyDeque
        {
            return self.start_composite(&name, Form::Queue, vec![value], s);
        }
        let var = self.writable(&name, s)?;
        let Value::Array(data) = &mut var.value else {
            unreachable!()
        };
        let mixed = || err(s, "VecDeque に異なる要素型を混在できません");
        match (value, kind) {
            (Value::Int(num), Shape::Plain | Shape::Reference) => {
                if var.shape.tuple_width().is_some() {
                    return Err(mixed());
                }
                if data.len() >= MAX_ARRAY {
                    return Err(err(s, "キューは 8,192 要素までです"));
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
            (Value::Array(row), Shape::Tuple(_)) => return self.push_tuple(name, row, front, s),
            _ => {
                return Err(err(
                    expr.span(),
                    "VecDeque には整数または整数2～4個のタプルが必要です",
                ))
            }
        }
        let value = Value::Array(data.clone());
        self.note(&name, None);
        self.emit(s, Action::VariableChanged { name, value })
    }

    pub(super) fn push_tuple(
        &mut self,
        name: String,
        row: Vec<i128>,
        front: bool,
        s: Span,
    ) -> Result<()> {
        let var = self.writable(&name, s)?;
        let width = row.len();
        let Value::Array(data) = &mut var.value else {
            return Err(err(s, "タプル配列が必要です"));
        };
        if var.fixed
            || !(2..=4).contains(&width)
            || !(matches!(var.shape, Shape::EmptyDeque)
                || var.shape == Shape::Plain && data.is_empty()
                || var.shape.tuple_width() == Some(width))
        {
            return Err(err(s, "要素型の異なるタプルは追加できません"));
        }
        if data.len() + width > MAX_ARRAY {
            return Err(err(s, format!("タプルは {} 組までです", MAX_ARRAY / width)));
        }
        var.shape = if var.shape.is_deque() {
            Shape::TupleDeque(width)
        } else {
            Shape::TupleVec(width)
        };
        if front {
            data.splice(..0, row);
        } else {
            data.extend(row);
        }
        // Commit a whole tuple in one event to keep checkpoints consistent.
        let value = Value::Array(data.clone());
        self.note(&name, None);
        self.emit(s, Action::VariableChanged { name, value })
    }

    pub(super) fn sequence_tuple(&mut self, name: &str, row: usize, s: Span) -> Result<Vec<i128>> {
        let width = self
            .variable(name, s)?
            .shape
            .tuple_width()
            .ok_or_else(|| err(s, "タプル列が必要です"))?;
        if row >= self.array(name, s)?.len() / width {
            return Err(err(s, "キューの添字が範囲外です"));
        }
        let mut values = Vec::with_capacity(width);
        let mut cells = Vec::with_capacity(width);
        for i in row * width..(row + 1) * width {
            values.push(self.iter_read(name, i, s)?);
            cells.push(vec![Origin {
                step: self.events.len(),
                ..Default::default()
            }]);
        }
        self.pending.cells = cells;
        Ok(values)
    }

    pub(super) fn sequence_tuple_end(
        &mut self,
        name: String,
        front: bool,
        pop: bool,
        unwrap: bool,
        s: Span,
    ) -> Result<Option<Value>> {
        let width = self
            .variable(&name, s)?
            .shape
            .tuple_width()
            .ok_or_else(|| err(s, "タプル列が必要です"))?;
        let len = self.array(&name, s)?.len() / width;
        if len == 0 {
            return if unwrap {
                Err(err(s, "空の VecDeque を取り出せません"))
            } else {
                Ok(None)
            };
        }
        let row = if front { 0 } else { len - 1 };
        let pair = self.sequence_tuple(&name, row, s)?;
        if pop {
            let Value::Array(data) = &mut self.writable(&name, s)?.value else {
                unreachable!()
            };
            data.drain(row * width..(row + 1) * width);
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
        values: Vec<i128>,
        body: &syn::Block,
    ) -> Result<()> {
        self.tuple_body(pat, values, body, None, TupleItem::Owned)
    }

    pub(super) fn start_item<'p>(
        &mut self,
        pat: &'p Pat,
        ordinal: Option<usize>,
    ) -> Result<&'p Pat> {
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        let pat = if let Some(index) = ordinal {
            match pat {
                Pat::Wild(_) => pat,
                Pat::Tuple(t) if t.elems.len() == 2 => {
                    let counter = &t.elems[0];
                    if !matches!(counter, Pat::Wild(_)) {
                        let (name, mutable) = binding(counter)?;
                        // The ordinal is generated by enumerate, independently of the payload cells.
                        let payload = std::mem::take(&mut self.pending);
                        self.declare(
                            name,
                            Variable {
                                shape: Shape::Plain,
                                value: Value::Int(index as i128),
                                mutable,
                                fixed: false,
                            },
                            counter.span(),
                        )?;
                        self.pending = payload;
                    }
                    &t.elems[1]
                }
                _ => return Err(err(pat.span(), "enumerate には (位置, 値) が必要です")),
            }
        } else {
            pat
        };
        Ok(pat)
    }

    pub(super) fn scalar_body(
        &mut self,
        f: &syn::ExprForLoop,
        value: Value,
        ordinal: Option<usize>,
        borrowed: bool,
    ) -> Result<()> {
        self.value_body(f, value, ordinal, borrowed, Shape::Plain)
    }
    pub(super) fn value_body(
        &mut self,
        f: &syn::ExprForLoop,
        value: Value,
        ordinal: Option<usize>,
        borrowed: bool,
        kind: Shape,
    ) -> Result<()> {
        self.typed_value_body(f, value, ordinal, borrowed, kind, self.number_type(&f.expr))
    }
    pub(super) fn typed_value_body(
        &mut self,
        f: &syn::ExprForLoop,
        value: Value,
        ordinal: Option<usize>,
        borrowed: bool,
        kind: Shape,
        item_type: Option<scalars::IntType>,
    ) -> Result<()> {
        let pat = self.start_item(&f.pat, ordinal)?;
        let (pat, shape) = match pat {
            Pat::Reference(p) if borrowed => (&*p.pat, kind),
            _ if borrowed && kind == Shape::Plain => (pat, Shape::Reference),
            _ => (pat, kind),
        };
        if !matches!(pat, Pat::Wild(_)) {
            let (name, mutable) = binding(pat)?;
            if let Some(ty) = item_type {
                self.frames
                    .last_mut()
                    .unwrap()
                    .integer_types
                    .insert(name.clone(), ty);
            }
            self.declare(
                name,
                Variable {
                    value,
                    // A mutable binding does not make an iter() reference writable.
                    mutable: mutable && shape != Shape::Reference,
                    shape,
                    fixed: false,
                },
                pat.span(),
            )?;
        }
        self.block(&f.body, false)?;
        self.leave_binding(f.body.brace_token.span.close())
    }

    pub(super) fn tuple_body(
        &mut self,
        pat: &Pat,
        values: Vec<i128>,
        body: &syn::Block,
        ordinal: Option<usize>,
        mode: TupleItem,
    ) -> Result<()> {
        self.typed_tuple_body(pat, values, body, ordinal, mode, &[])
    }
    pub(super) fn typed_tuple_body(
        &mut self,
        pat: &Pat,
        values: Vec<i128>,
        body: &syn::Block,
        ordinal: Option<usize>,
        mode: TupleItem,
        widths: &[Option<scalars::IntType>],
    ) -> Result<()> {
        let pat = self.start_item(pat, ordinal)?;
        let (pat, mode) = if let Pat::Reference(p) = pat {
            (&*p.pat, TupleItem::Owned)
        } else {
            (pat, mode)
        };
        match pat {
            // The ordinal and the fields are all part of one pattern.
            Pat::Tuple(t) => self.unpack_pattern(t, &values, mode, false)?,
            Pat::Wild(_) => (),
            _ => {
                let (name, mutable) = binding(pat)?;
                if let TupleItem::Counts { widths, .. } = mode {
                    self.frames
                        .last_mut()
                        .unwrap()
                        .tuple_types
                        .insert(name.clone(), widths.to_vec());
                }
                self.declare(
                    name,
                    Variable {
                        shape: if matches!(mode, TupleItem::Borrowed) {
                            Shape::RefTuple(values.len())
                        } else {
                            Shape::Tuple(values.len())
                        },
                        value: Value::Array(values),
                        mutable,
                        fixed: false,
                    },
                    pat.span(),
                )?;
            }
        }
        let frame = self.frames.last_mut().unwrap();
        match pat {
            Pat::Tuple(t) => {
                for (p, width) in t.elems.iter().zip(widths) {
                    let p = if let Pat::Reference(r) = p {
                        &*r.pat
                    } else {
                        p
                    };
                    if let (Pat::Ident(id), Some(ty)) = (p, width) {
                        frame.integer_types.insert(id.ident.to_string(), *ty);
                    }
                }
            }
            Pat::Ident(id) if !widths.is_empty() => {
                frame
                    .tuple_types
                    .insert(id.ident.to_string(), widths.to_vec());
            }
            _ => {}
        }
        self.block(body, false)?;
        self.leave_binding(body.brace_token.span.close())
    }
}
