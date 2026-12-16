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
    pub(super) fn segment_debug(&self, e: &Expr, data: &[i64]) -> Option<String> {
        let name = ident(clone_source(e)).ok()?;
        let Shape::Segments(kind, offsets) = &self.variable(&name, e.span()).ok()?.shape else {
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
