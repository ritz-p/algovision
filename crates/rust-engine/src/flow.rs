use super::*;
use syn::BinOp;

const LIMIT: usize = 24;
pub(super) fn add_input(inputs: &mut Vec<Origin>, partial: &mut bool, origin: Origin) {
    if inputs.contains(&origin) {
        return;
    }
    if inputs.len() >= LIMIT {
        *partial = true;
    } else {
        inputs.push(origin);
    }
}

pub fn input_cost(data: &Inputs) -> usize {
    (data.inputs.len() + data.indices.len() + data.cells.iter().map(|c| c.len() + 1).sum::<usize>())
        * 32
        + if data.operands.is_some() { 48 } else { 0 }
        + data.expression.as_ref().map_or(0, String::len)
}

pub struct Writers {
    pub last: Origin,
    cells: Vec<Origin>,
}
impl Writers {
    fn new(last: Origin, value: &Value) -> Self {
        let len = match value {
            Value::Array(data) | Value::Matrix { data, .. } => data.len(),
            _ => 0,
        };
        Self {
            last,
            cells: (0..len)
                .map(|index| Origin {
                    index: Some(index),
                    ..last
                })
                .collect(),
        }
    }
}

/// A direct copy preserves indices. Array constructors and element reads do not.
pub fn binding_source(expr: &Expr) -> Option<&Expr> {
    match expr {
        Expr::Path(_) => Some(expr),
        Expr::Paren(p) => binding_source(&p.expr),
        Expr::Unary(u)
            if matches!(u.op, syn::UnOp::Deref(_)) && matches!(&*u.expr, Expr::Path(_)) =>
        {
            Some(&u.expr)
        }
        _ => None,
    }
}

pub fn expression(expr: &Expr) -> Inputs {
    let operator = match expr {
        Expr::Binary(b) => match b.op {
            BinOp::Add(_) | BinOp::AddAssign(_) => Some("+"),
            BinOp::Sub(_) | BinOp::SubAssign(_) => Some("-"),
            BinOp::Mul(_) | BinOp::MulAssign(_) => Some("*"),
            BinOp::Div(_) | BinOp::DivAssign(_) => Some("/"),
            BinOp::Rem(_) | BinOp::RemAssign(_) => Some("%"),
            BinOp::BitAnd(_) => Some("&"),
            BinOp::BitOr(_) => Some("|"),
            BinOp::BitXor(_) => Some("^"),
            BinOp::Shl(_) => Some("<<"),
            BinOp::Shr(_) => Some(">>"),
            _ => None,
        },
        Expr::Paren(p) => return expression(&p.expr),
        Expr::Return(r) => {
            return r
                .expr
                .as_ref()
                .map_or_else(Inputs::default, |e| expression(e))
        }
        _ => None,
    };
    let expression = expr
        .span()
        .source_text()
        .map(|s| s.chars().take(96).collect());
    // Keep the displayed expression intact. A direct copy can reuse the
    // source's existing cell history, even for a commented or long dereference.
    Inputs {
        direct_binding: binding_source(expr).is_some(),
        expression,
        operator,
        ..Default::default()
    }
}

impl Machine<'_> {
    fn writers(&mut self, name: &str) -> Option<&mut Writers> {
        self.frames[self.base..]
            .iter_mut()
            .rev()
            .filter(|f| self.entry_owner.is_none_or(|owner| f.id == owner))
            .find_map(|f| f.versions.get_mut(name))
    }
    pub fn capture_row(&mut self, name: &str) {
        if let Some(w) = self.writers(name) {
            self.pending.cells = w.cells.iter().map(|&origin| vec![origin]).collect();
        }
    }
    pub(super) fn capture_row_range(&mut self, name: &str, range: std::ops::Range<usize>) {
        self.pending.cells = self
            .writers(name)
            .and_then(|w| w.cells.get(range))
            .unwrap_or_default()
            .iter()
            .map(|&origin| vec![origin])
            .collect();
    }
    // Isolate the address even if this expression already used the same
    // variable. Restore the enclosing inputs before emitting the read itself.
    pub fn address_inputs<T>(
        &mut self,
        evaluate: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<(T, Inputs)> {
        let outer = std::mem::take(&mut self.pending);
        let result = evaluate(self);
        let address = std::mem::replace(&mut self.pending, outer);
        let value = result?;
        self.merge_inputs(&address);
        Ok((value, address))
    }
    pub fn merge_inputs(&mut self, inputs: &Inputs) {
        for &origin in &inputs.inputs {
            self.add_origin(origin)
        }
        self.pending.partial |= inputs.partial;
    }
    pub fn add_origin(&mut self, origin: Origin) {
        if self.profile.is_some() {
            return;
        }
        add_input(&mut self.pending.inputs, &mut self.pending.partial, origin);
    }
    pub fn note(&mut self, name: &str, index: Option<usize>) {
        if self.profile.is_some() {
            return;
        }
        if let Some(w) = self.writers(name) {
            let origin = index
                .and_then(|i| w.cells.get(i).copied())
                .unwrap_or(w.last);
            self.add_origin(origin);
        }
    }
    // Producers are resolved while evaluating the AST, before scope exit or
    // mutation. No additional playback steps are needed.
    pub fn provenance(&mut self, action: &Action, step: usize) -> Option<Flow> {
        let here = Origin {
            step,
            ..Default::default()
        };
        let mut flow = Flow {
            guard: self.guard,
            ..Default::default()
        };
        match action {
            Action::FunctionEntered { args, .. } => {
                let f = self.frames.last_mut()?;
                for (i, (name, value)) in args.iter().enumerate() {
                    f.versions.insert(
                        name.clone(),
                        Writers::new(
                            Origin {
                                arg: Some(i),
                                ..here
                            },
                            value,
                        ),
                    );
                }
                return Some(flow);
            }
            Action::VariableDeclared { name, value } | Action::ArrayCreated { name, value, .. } => {
                self.frames
                    .last_mut()?
                    .versions
                    .insert(name.clone(), Writers::new(here, value));
            }
            Action::VariableChanged { name, value } => {
                *self.writers(name)? = Writers::new(here, value)
            }
            Action::ArrayRead { name, index, .. } | Action::ArrayRemove { name, index, .. } => {
                let w = self.writers(name)?;
                flow.data.inputs.push(*w.cells.get(*index)?);
                if matches!(action, Action::ArrayRemove { .. }) {
                    w.cells.remove(*index);
                    w.last = here;
                }
                self.add_origin(here);
                return Some(flow);
            }
            Action::ArraySwap { name, left, right } => {
                let w = self.writers(name)?;
                // The first input produced the new left cell, the second the right.
                flow.data.inputs = vec![w.cells[*right], w.cells[*left]];
                for &i in [left, right] {
                    w.cells[i] = Origin {
                        index: Some(i),
                        ..here
                    };
                }
                w.last = here;
                flow.data.indices = self.pending.inputs.clone();
                flow.data.partial = self.pending.partial;
                return Some(flow);
            }
            Action::ArrayWrite { name, index, value } => {
                let w = self.writers(name)?;
                w.last = here;
                let cell = Origin {
                    index: Some(*index),
                    ..here
                };
                if value.is_none() {
                    flow.data.inputs.push(w.cells.pop()?);
                    return Some(flow);
                } else if *index == w.cells.len() {
                    w.cells.push(cell)
                } else {
                    w.cells[*index] = cell
                }
            }
            Action::Comparison { .. }
            | Action::ConditionEvaluated { .. }
            | Action::FunctionReturned {
                result: Some(_), ..
            }
            | Action::Output { .. } => (),
            _ => return None,
        }
        flow.data = self.pending.clone();
        Some(flow)
    }
}
