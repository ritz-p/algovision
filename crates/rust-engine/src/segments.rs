//! Variable-width input rows use the same flat cell indices as the trace.
use super::*;
use std::ops::Range;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum RowKind {
    Numbers,
    Weighted,
    Chars,
    Bools,
    Text,
}
impl RowKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Numbers => "Vec<Vec<int>>",
            Self::Weighted => "Vec<Vec<(int,int)>>",
            Self::Chars => "Vec<Vec<char>>",
            Self::Bools => "Vec<Vec<bool>>",
            Self::Text => "Vec<String>",
        }
    }
}
pub(super) fn bounds(offsets: &[usize], row: usize, s: Span) -> Result<Range<usize>> {
    if row >= offsets.len() - 1 {
        return Err(err(s, "行番号が配列の範囲外です"));
    }
    Ok(offsets[row]..offsets[row + 1])
}
pub(super) fn text(data: &[i128]) -> String {
    data.iter()
        .filter_map(|&n| char::from_u32(n as u32))
        .collect()
}
impl Machine<'_> {
    pub(super) fn push_neighbor(&mut self, row: &syn::ExprIndex, expr: &Expr) -> Result<()> {
        let s = row.span();
        let name = ident(&row.expr)?;
        let (r, address) = self.address_inputs(|vm| vm.index(&row.index))?;
        let (element, values) = if matches!(expr, Expr::Tuple(_)) {
            let Expr::Tuple(t) = expr else { unreachable!() };
            let (pair, kind) = self.tuple_value(t)?;
            if kind == Shape::Composite {
                let var = self.writable(&name, s)?;
                let (Shape::Segments(RowKind::Numbers, off), Value::Array(a)) =
                    (&var.shape, &var.value)
                else {
                    return Err(err(s, "行の要素型が一致しません"));
                };
                if !a.is_empty() || r >= off.len() - 1 {
                    return Err(err(s, "行の要素型または添字が不正です"));
                }
                let mut rows = vec![composite::group(Form::Vector, vec![]); off.len() - 1];
                rows[r] = composite::group(Form::Vector, vec![pair]);
                var.value = composite::group(Form::Vector, rows);
                var.shape = Shape::Composite;
                return self.commit_composite(&name, s);
            }
            let Value::Array(p) = pair else {
                return Err(err(s, "整数ペアが必要です"));
            };
            if p.len() != 2 {
                return Err(err(s, "整数ペアが必要です"));
            }
            (RowKind::Weighted, p)
        } else {
            let hint = self.element_hint(&name, expr);
            match self.eval_with_hint(expr, hint.as_deref())? {
                Value::Int(n) => (RowKind::Numbers, vec![n]),
                Value::Character(c) => (RowKind::Chars, vec![c as i128]),
                Value::Bool(b) => (RowKind::Bools, vec![i128::from(b)]),
                _ => return Err(err(s, "行の要素型が一致しません")),
            }
        };
        let width = values.len();
        let var = self.writable(&name, s)?;
        let (Shape::Segments(kind, offsets), Value::Array(data)) = (&mut var.shape, &mut var.value)
        else {
            return Err(err(s, "可変長の行が必要です"));
        };
        if data.is_empty() && *kind == RowKind::Numbers {
            *kind = element;
        }
        if *kind != element {
            return Err(err(s, "行の要素型が一致しません"));
        }
        if data.len() + width > MAX_ARRAY {
            return Err(err(s, "配列は合計 8,192 要素までです"));
        }
        let index = bounds(offsets, r, s)?.end;
        data.splice(index..index, values);
        for n in &mut offsets[r + 1..] {
            *n += width;
        }
        let value = Value::Array(data.clone());
        // Insert one dependency and shift the previous origins along with the data.
        self.capture_row(&name);
        if index <= self.pending.cells.len() {
            for _ in 0..width {
                self.pending
                    .cells
                    .insert(index, self.pending.inputs.clone());
            }
        }
        self.emit_with_address(s, Action::VariableChanged { name, value }, Some(address))
    }
    pub(super) fn row_iterator(&mut self, e: &Expr) -> Result<Option<(String, usize)>> {
        let row = match e {
            Expr::Reference(r) if r.mutability.is_none() => &*r.expr,
            Expr::MethodCall(m) if m.method == "iter" && m.args.is_empty() => &*m.receiver,
            _ => return Ok(None),
        };
        let Expr::Index(i) = row else { return Ok(None) };
        if matches!(&*i.index, Expr::Range(_)) {
            return Ok(None);
        }
        let Ok(name) = ident(&i.expr) else {
            return Ok(None);
        };
        if !self.is_row_collection(&name) {
            return Ok(None);
        }
        Ok(Some((name, self.index(&i.index)?)))
    }
    pub(super) fn adjacency_loop(
        &mut self,
        f: &syn::ExprForLoop,
        name: &str,
        row: usize,
        indexed: bool,
    ) -> Result<()> {
        let s = f.span();
        let shape = self.row_kind(name, s)?;
        let (range, len) = self.row_bounds(name, row, s)?;
        let width = if shape == Shape::Pairs { 2 } else { 1 };
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for (j, index) in range.step_by(width).enumerate() {
            if self.row_bounds(name, row, s)?.1 != len {
                return Err(err(s, "反復中に隣接リストの長さが変わりました"));
            }
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let v = self.iter_read(name, index, s)?;
            if width == 2 {
                let first = std::mem::take(&mut self.pending.inputs);
                let w = self.iter_read(name, index + 1, s)?;
                self.pending.cells = vec![first, std::mem::take(&mut self.pending.inputs)];
                self.tuple_body(
                    &f.pat,
                    vec![v, w],
                    &f.body,
                    indexed.then_some(j),
                    deque::TupleItem::Borrowed,
                )?;
            } else {
                let value = match shape {
                    Shape::Chars => eval::character(v, s)?,
                    Shape::Bools => Value::Bool(v != 0),
                    _ => Value::Int(v),
                };
                self.scalar_body(f, value, indexed.then_some(j), true)?;
            }
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn segment_name(&self, e: &Expr) -> Option<String> {
        let Expr::Path(_) = e else { return None };
        let name = ident(e).ok()?;
        self.is_row_collection(&name).then_some(name)
    }
    pub(super) fn segment_iterator(&self, e: &Expr) -> Option<String> {
        let expr = match e {
            Expr::Reference(r) if r.mutability.is_none() => &*r.expr,
            Expr::MethodCall(m)
                if m.args.is_empty() && (m.method == "iter" || m.method == "into_iter") =>
            {
                &*m.receiver
            }
            _ => e,
        };
        self.segment_name(expr)
    }
    fn is_row_collection(&self, name: &str) -> bool {
        self.variable(name, Span::call_site()).is_ok_and(|v| {
            matches!(
                (&v.shape, &v.value),
                (Shape::Segments(..), _)
                    | (
                        Shape::Plain | Shape::Bools | Shape::Chars,
                        Value::Matrix { .. }
                    )
            )
        })
    }
    pub(super) fn row_kind(&self, name: &str, s: Span) -> Result<Shape> {
        Ok(match self.variable(name, s)?.shape {
            Shape::Chars | Shape::RefCharItems | Shape::Segments(RowKind::Chars, _) => Shape::Chars,
            Shape::Bools | Shape::Cube(_, _, true) | Shape::Segments(RowKind::Bools, _) => {
                Shape::Bools
            }
            Shape::Segments(RowKind::Weighted, _) => Shape::Pairs,
            _ => Shape::Plain,
        })
    }
    pub(super) fn row_bounds(
        &self,
        name: &str,
        row: usize,
        s: Span,
    ) -> Result<(Range<usize>, usize)> {
        let v = self.variable(name, s)?;
        match (&v.shape, &v.value) {
            (Shape::Segments(_, offsets), Value::Array(a)) => {
                Ok((bounds(offsets, row, s)?, a.len()))
            }
            (_, Value::Matrix { data, cols }) if row < data.len() / cols => {
                Ok((row * cols..(row + 1) * cols, data.len()))
            }
            _ => Err(err(s, "行の範囲外です")),
        }
    }
    pub(super) fn read_segment(&mut self, name: &str, row: usize, s: Span) -> Result<Value> {
        if matches!(self.variable(name, s)?.value, Value::Matrix { .. }) {
            return self.tuple_row(name, row, s).map(Value::Array);
        }
        let Shape::Segments(kind, offsets) = &self.variable(name, s)?.shape else {
            return Err(err(s, "行が必要です"));
        };
        let range = bounds(offsets, row, s)?;
        let kind = *kind;
        let values = self.array(name, s)?[range.clone()].to_vec();
        if values.is_empty() {
            self.note(name, None)
        }
        for (index, &value) in range.zip(&values) {
            self.emit(
                s,
                Action::ArrayRead {
                    name: name.to_owned(),
                    index,
                    value,
                },
            )?;
        }
        Ok(match kind {
            RowKind::Text => Value::Text(text(&values)),
            RowKind::Weighted => Value::Matrix {
                data: values,
                cols: 2,
            },
            _ => Value::Array(values),
        })
    }
    pub(super) fn segment_debug(shape: &Shape, data: &[i128]) -> Option<String> {
        if matches!(shape, Shape::Chars | Shape::SharedChars) {
            return Some(format!("{:?}", text(data).chars().collect::<Vec<_>>()));
        }
        let Shape::Segments(kind, offsets) = shape else {
            return None;
        };
        let rows = offsets
            .windows(2)
            .map(|w| {
                let row = &data[w[0]..w[1]];
                match kind {
                    RowKind::Numbers => format!("{row:?}"),
                    RowKind::Weighted => format!(
                        "{:?}",
                        row.as_chunks::<2>()
                            .0
                            .iter()
                            .map(|p| (p[0], p[1]))
                            .collect::<Vec<_>>()
                    ),
                    RowKind::Text => format!("{:?}", text(row)),
                    RowKind::Bools => {
                        format!("{:?}", row.iter().map(|n| *n != 0).collect::<Vec<_>>())
                    }
                    RowKind::Chars => format!("{:?}", text(row).chars().collect::<Vec<_>>()),
                }
            })
            .collect::<Vec<_>>();
        Some(format!("[{}]", rows.join(", ")))
    }
    pub(super) fn segment_loop(
        &mut self,
        f: &syn::ExprForLoop,
        name: &str,
        indexed: bool,
    ) -> Result<()> {
        let s = f.span();
        let var = self.variable(name, s)?;
        let count = match (&var.shape, &var.value) {
            (Shape::Segments(_, offsets), _) => offsets.len() - 1,
            (_, Value::Matrix { data, cols }) => data.len() / cols,
            _ => return Err(err(s, "行が必要です")),
        };
        let shape = self.row_kind(name, s)?;
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for i in 0..count {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let row = self.read_segment(name, i, s)?;
            self.value_body(f, row, indexed.then_some(i), false, shape.clone())?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
}
