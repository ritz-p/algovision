//! Variable-width input rows use the same flat cell indices as the trace.
use super::*;
use std::ops::Range;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum RowKind {
    Numbers,
    Chars,
    Text,
}
impl RowKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Numbers => "Vec<Vec<int>>",
            Self::Chars => "Vec<Vec<char>>",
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
pub(super) fn text(data: &[i64]) -> String {
    data.iter()
        .filter_map(|&n| char::from_u32(n as u32))
        .collect()
}
impl Machine<'_> {
    pub(super) fn push_neighbor(&mut self, row: &syn::ExprIndex, expr: &Expr) -> Result<()> {
        let s = row.span();
        let name = ident(&row.expr)?;
        let (r, address) = self.address_inputs(|vm| vm.index(&row.index))?;
        let v = self.integer(expr)?;
        let var = self.writable(&name, s)?;
        let (Shape::Segments(RowKind::Numbers, offsets), Value::Array(data)) =
            (&mut var.shape, &mut var.value)
        else {
            return Err(err(s, "整数の可変長配列が必要です"));
        };
        if data.len() >= MAX_ARRAY {
            return Err(err(s, "配列は合計 1,024 要素までです"));
        }
        let index = bounds(offsets, r, s)?.end;
        data.insert(index, v);
        for n in &mut offsets[r + 1..] {
            *n += 1;
        }
        let value = Value::Array(data.clone());
        // Insert one dependency and shift the previous origins along with the data.
        self.capture_row(&name);
        if index <= self.pending.cells.len() {
            self.pending
                .cells
                .insert(index, self.pending.inputs.clone());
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
        let Some(name) = self.segment_name(&i.expr) else {
            return Ok(None);
        };
        Ok(Some((name, self.index(&i.index)?)))
    }
    pub(super) fn adjacency_loop(
        &mut self,
        f: &syn::ExprForLoop,
        name: &str,
        row: usize,
    ) -> Result<()> {
        let s = f.span();
        let Shape::Segments(RowKind::Numbers, offsets) = &self.variable(name, s)?.shape else {
            return Err(err(s, "整数の行が必要です"));
        };
        let range = bounds(offsets, row, s)?;
        let len = self.array(name, s)?.len();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for index in range {
            if self.array(name, s)?.len() != len {
                return Err(err(s, "反復中に隣接リストの長さが変わりました"));
            }
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let v = self.iter_read(name, index, s)?;
            self.scoped(&f.body, Some((&f.pat, v, None)), false)?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn segment_name(&self, e: &Expr) -> Option<String> {
        let Expr::Path(_) = e else { return None };
        let name = ident(e).ok()?;
        matches!(
            self.variable(&name, e.span()).ok()?.shape,
            Shape::Segments(..)
        )
        .then_some(name)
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
    pub(super) fn read_segment(&mut self, name: &str, row: usize, s: Span) -> Result<Value> {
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
        if kind == RowKind::Text {
            Ok(Value::Text(text(&values)))
        } else {
            Ok(Value::Array(values))
        }
    }
    pub(super) fn segment_debug(shape: &Shape, data: &[i64]) -> Option<String> {
        let Shape::Segments(kind, offsets) = shape else {
            return None;
        };
        let rows = offsets
            .windows(2)
            .map(|w| {
                let row = &data[w[0]..w[1]];
                match kind {
                    RowKind::Numbers => format!("{row:?}"),
                    RowKind::Text => format!("{:?}", text(row)),
                    RowKind::Chars => format!("{:?}", text(row).chars().collect::<Vec<_>>()),
                }
            })
            .collect::<Vec<_>>();
        Some(format!("[{}]", rows.join(", ")))
    }
    pub(super) fn segment_loop(&mut self, f: &syn::ExprForLoop, name: &str) -> Result<()> {
        let s = f.span();
        let Shape::Segments(kind, offsets) = &self.variable(name, s)?.shape else {
            return Err(err(s, "行が必要です"));
        };
        let count = offsets.len() - 1;
        let chars = *kind == RowKind::Chars;
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for i in 0..count {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let row = self.read_segment(name, i, s)?;
            self.push_binding(&f.pat, row)?;
            if chars {
                let (n, _) = binding(&f.pat)?;
                if let Some(v) = self.frames.last_mut().and_then(|f| f.vars.get_mut(&n)) {
                    v.shape = Shape::Chars
                }
            }
            self.block(&f.body, false)?;
            self.leave_binding(f.body.brace_token.span.close())?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
}
