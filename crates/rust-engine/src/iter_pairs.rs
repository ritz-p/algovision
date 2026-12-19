//! Evaluate integer iterator pairs lazily so early exit does not read later cells.
use super::*;

pub(super) struct Pairs {
    left: String,
    indices: Vec<usize>,
    right: Option<(String, Vec<usize>)>,
}
impl Pairs {
    pub fn len(&self) -> usize {
        self.indices.len()
    }
}
impl Machine<'_> {
    pub(super) fn pairs(&mut self, e: &Expr) -> Result<Option<Pairs>> {
        let Expr::MethodCall(m) = e else {
            return Ok(None);
        };
        let zip = m.method == "zip" && m.args.len() == 1;
        if !zip && !(m.method == "enumerate" && m.args.is_empty()) {
            return Ok(None);
        }
        let mut parse = |expr: &Expr| {
            let extra::Iteration {
                name,
                indices,
                indexed,
                ..
            } = self.iterator(expr)?;
            if indexed || !matches!(self.variable(&name, expr.span())?.value, Value::Array(_)) {
                return Err(err(expr.span(), "整数の一次元配列を指定してください"));
            }
            Ok((name, indices))
        };
        let (left, mut indices) = parse(&m.receiver)?;
        let right = if zip {
            let other = parse(&m.args[0])?;
            indices.truncate(other.1.len());
            Some(other)
        } else {
            None
        };
        Ok(Some(Pairs {
            left,
            indices,
            right,
        }))
    }
    pub(super) fn pair_read(&mut self, p: &Pairs, j: usize, s: Span) -> Result<[i128; 2]> {
        let x = self.iter_read(&p.left, p.indices[j], s)?;
        let first = std::mem::take(&mut self.pending.inputs);
        if let Some((name, indices)) = &p.right {
            let y = self.iter_read(name, indices[j], s)?;
            self.pending.cells = vec![first, std::mem::take(&mut self.pending.inputs)];
            Ok([x, y])
        } else {
            self.pending.cells = vec![vec![], first];
            Ok([j as i128, x])
        }
    }
    pub(super) fn pair_loop(&mut self, f: &syn::ExprForLoop, p: Pairs) -> Result<()> {
        let s = f.span();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for j in 0..p.len() {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let [x, y] = self.pair_read(&p, j, s)?;
            self.scoped(&f.body, Some((&f.pat, y, Some(x))), false)?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn pair_collect(&mut self, p: &Pairs, s: Span) -> Result<Value> {
        if p.len() > MAX_ARRAY / 2 {
            return Err(err(s, "ペアは4,096組までです"));
        }
        let mut data = Vec::new();
        let mut cells = Vec::new();
        for j in 0..p.len() {
            data.extend(self.pair_read(p, j, s)?);
            cells.append(&mut self.pending.cells);
        }
        self.pending.cells = cells;
        Ok(Value::Matrix { data, cols: 2 })
    }
    pub(super) fn push_pair(&mut self, pat: &Pat, pair: [i128; 2]) -> Result<()> {
        let Pat::Tuple(t) = pat else {
            return Err(err(pat.span(), "ペアには (a, b) を指定してください"));
        };
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        self.unpack(t, &pair)
    }
}
