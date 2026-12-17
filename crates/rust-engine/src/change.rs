use super::*;

#[derive(serde::Deserialize)]
#[serde(untagged)]
pub enum Replacement {
    Int(i64),
    Decimal(String),
    Bool(bool),
}

#[derive(serde::Deserialize)]
pub struct Change {
    pub step: usize,
    pub scope: usize,
    pub name: String,
    pub index: Option<usize>,
    pub value: Replacement,
}

impl Machine<'_> {
    // Apply once, between statements. A read or comparison can occur in the
    // middle of an expression whose operands already live on the evaluator stack.
    pub(super) fn apply_change(&mut self, at: Span) -> Result<()> {
        let Change {
            scope,
            name,
            index,
            value,
            ..
        } = self.change.take().unwrap();
        if !matches!(
            self.events.last().map(|e| &e.action),
            Some(Action::LineExecuted)
        ) {
            return Err(err(at, "文の開始位置でのみ変更できます"));
        }
        self.variable(&name, at)?;
        let frame = self.frames[self.base..]
            .iter_mut()
            .rev()
            .find(|f| f.vars.contains_key(&name))
            .unwrap();
        if frame.id != scope
            || frame
                .loans
                .get(&name)
                .is_some_and(|loans| !loans.is_empty())
        {
            return Err(err(at, "スコープが異なるか借用中の変数です"));
        }
        let var = frame.vars.get_mut(&name).unwrap();
        let value = match value {
            Replacement::Int(n) => Value::Int(i128::from(n)),
            Replacement::Bool(b) => Value::Bool(b),
            Replacement::Decimal(text) if matches!(var.value, Value::Float(_)) => {
                numeric::float(text.parse().map_err(|_| err(at, "小数が必要です"))?, at)?
            }
            Replacement::Decimal(text) => Value::Int(
                text.parse::<i128>()
                    .ok()
                    .filter(|n| (MIN_INT..=MAX_INT).contains(n))
                    .ok_or_else(|| err(at, "整数の範囲外です"))?,
            ),
        };
        if var.shape != Shape::Plain {
            return Err(err(at, "未対応の変数です"));
        }
        // Debugger substitutions may also change immutable bindings, without
        // granting mutability to later statements in the user's program.
        let action = match (&mut var.value, index, value) {
            (Value::Int(x), None, Value::Int(v)) => {
                *x = v;
                Action::VariableChanged {
                    name,
                    value: Value::Int(v),
                }
            }
            (Value::Float(x), None, Value::Float(v)) => {
                *x = v;
                Action::VariableChanged {
                    name,
                    value: Value::Float(v),
                }
            }
            (Value::Bool(x), None, Value::Bool(v)) => {
                *x = v;
                Action::VariableChanged {
                    name,
                    value: Value::Bool(v),
                }
            }
            (Value::Array(a), Some(i), Value::Int(v)) => {
                *a.get_mut(i).ok_or_else(|| err(at, "配列の範囲外です"))? = v;
                Action::ArrayWrite {
                    name,
                    index: i,
                    value: Some(v),
                }
            }
            _ => {
                return Err(err(
                    at,
                    "整数、bool、一次元整数配列の要素を指定してください",
                ))
            }
        };
        self.emit(at, action)
    }
}
