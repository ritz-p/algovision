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
            || frame.shared_slices.contains(&name)
            || frame.reference_params.contains(&name)
            || frame.entries.contains_key(&name)
            || frame
                .loans
                .get(&name)
                .is_some_and(|loans| !loans.is_empty())
        {
            return Err(err(at, "スコープが異なるか借用中の変数です"));
        }
        let var = frame.vars.get_mut(&name).unwrap();
        let invalid = || err(at, "指定した型・添字では変更できません");
        let character = |s: String| {
            s.chars()
                .next()
                .filter(|c| c.len_utf8() == s.len())
                .ok_or_else(|| err(at, "1 文字を指定してください"))
        };
        let number = |r: Replacement| -> Result<i128> {
            let n = match r {
                Replacement::Int(n) => i128::from(n),
                Replacement::Decimal(t) => t.parse::<i128>().map_err(|_| invalid())?,
                _ => return Err(invalid()),
            };
            let kind = if matches!(var.shape, Shape::Tuple(_)) {
                frame
                    .tuple_types
                    .get(&name)
                    .and_then(|v| v.get(index?))
                    .copied()
                    .flatten()
            } else {
                frame.integer_types.get(&name).copied()
            };
            let (min, max) = kind.map(|t| t.limits()).unwrap_or((MIN_INT, MAX_INT));
            if !(min.max(MIN_INT)..=max.min(MAX_INT)).contains(&n) {
                return Err(err(at, "整数の範囲外です"));
            }
            Ok(n)
        };
        // Change one element in place. Never reorder a map or replace a key.
        let action = if let Some(i) = index {
            let n = match (&var.shape, value) {
                (
                    Shape::Chars | Shape::Segments(RowKind::Chars | RowKind::Text, _),
                    Replacement::Decimal(t),
                ) => character(t)? as i128,
                (
                    Shape::Bools | Shape::Cube(_, _, true) | Shape::Segments(RowKind::Bools, _),
                    Replacement::Bool(b),
                ) => i128::from(b),
                (Shape::Map | Shape::RefKeyMap | Shape::OrderedMap, r) if i % 2 == 1 => number(r)?,
                (
                    Shape::Plain
                    | Shape::Tuple(_)
                    | Shape::TupleVec(_)
                    | Shape::TupleDeque(_)
                    | Shape::Deque
                    | Shape::Pairs
                    | Shape::Tuples
                    | Shape::Cube(_, _, false)
                    | Shape::Segments(RowKind::Numbers | RowKind::Weighted, _),
                    r,
                ) => number(r)?,
                _ => return Err(invalid()),
            };
            let (Value::Array(data) | Value::Matrix { data, .. }) = &mut var.value else {
                return Err(invalid());
            };
            *data.get_mut(i).ok_or_else(|| err(at, "配列の範囲外です"))? = n;
            Action::ArrayWrite {
                name,
                index: i,
                value: Some(n),
            }
        } else {
            if var.shape != Shape::Plain {
                return Err(invalid());
            }
            var.value = match (&var.value, value) {
                (Value::Text(_), Replacement::Decimal(t)) if t.len() <= MAX_SOURCE => {
                    Value::Text(t)
                }
                (Value::Character(_), Replacement::Decimal(t)) => Value::Character(character(t)?),
                (Value::Bool(_), Replacement::Bool(b)) => Value::Bool(b),
                (Value::Float(_), Replacement::Decimal(t)) => {
                    numeric::float(t.parse().map_err(|_| err(at, "小数が必要です"))?, at)?
                }
                (Value::Int(_), r) => Value::Int(number(r)?),
                _ => return Err(invalid()),
            };
            Action::VariableChanged {
                name,
                value: var.value.clone(),
            }
        };
        self.emit(at, action)
    }
}
