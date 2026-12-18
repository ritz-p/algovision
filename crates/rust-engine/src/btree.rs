use super::*;
use syn::{GenericArgument, PathArguments, Type};

// Width zero is an empty set with no type annotation or inserted keys yet.
pub(super) fn width(path: &syn::Path) -> Result<usize> {
    let Some(seg) = path.segments.iter().find(|x| x.ident == "BTreeSet") else {
        return Ok(0);
    };
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return Ok(0);
    };
    let int = |t: &Type| calls::integer_type(t) || matches!(t, Type::Infer(_));
    if args.args.len() == 1 {
        match args.args.first() {
            Some(GenericArgument::Type(Type::Infer(_))) => return Ok(0),
            Some(GenericArgument::Type(t)) if int(t) => return Ok(1),
            Some(GenericArgument::Type(Type::Tuple(t)))
                if (2..=4).contains(&t.elems.len()) && t.elems.iter().all(int) =>
            {
                return Ok(t.elems.len())
            }
            _ => (),
        }
    }
    Err(err(
        seg.span(),
        "BTreeSet のキーは整数または整数2～4個のタプルです",
    ))
}

impl Machine<'_> {
    pub(super) fn set_key(&mut self, expr: &Expr, width: usize) -> Result<Vec<i128>> {
        let expr = if let Expr::Reference(r) = expr {
            &r.expr
        } else {
            expr
        };
        let row = match self.initializer(expr)? {
            (Value::Int(x), Shape::Plain | Shape::Reference) => vec![x],
            (Value::Array(row), Shape::Tuple(2..=4) | Shape::RefTuple(2..=4)) => {
                if let Some(path) = flow::binding_source(expr) {
                    self.capture_row(&ident(path)?);
                }
                row
            }
            _ => return Err(err(expr.span(), "整数または整数2～4個のタプルが必要です")),
        };
        if width != 0 && width != row.len() {
            return Err(err(expr.span(), "BTreeSet のキーの型が一致しません"));
        }
        Ok(row)
    }

    pub(super) fn set_from(&mut self, expr: &Expr, mut width: usize) -> Result<(Value, Shape)> {
        let mut keys = std::collections::BTreeMap::new();
        if let Expr::Array(a) = expr {
            for e in &a.elems {
                let (row, inputs) = self.address_inputs(|vm| vm.set_key(e, width))?;
                width = row.len();
                keys.entry(row).or_insert_with(|| key_cells(inputs, width));
                if keys.len() * width > MAX_ARRAY {
                    return Err(err(expr.span(), "集合が大きすぎます"));
                }
            }
        } else {
            let (v, shape) = self.initializer(expr)?;
            let (data, w) = match (v, shape) {
                (Value::Array(a), Shape::Plain) => (a, 1),
                (Value::Matrix { data, cols: w }, Shape::Plain | Shape::Tuples | Shape::Pairs)
                    if (2..=4).contains(&w) =>
                {
                    (data, w)
                }
                _ => return Err(err(expr.span(), "整数または整数タプルの配列が必要です")),
            };
            if width != 0 && width != w {
                return Err(err(expr.span(), "集合のキーの型が一致しません"));
            }
            width = w;
            if let Some(path) = flow::binding_source(expr) {
                self.capture_row(&ident(path)?);
            }
            let cells = std::mem::take(&mut self.pending.cells);
            for (i, row) in data.chunks_exact(w).enumerate() {
                keys.entry(row.to_vec()).or_insert_with(|| {
                    cells
                        .get(i * w..i * w + w)
                        .map_or_else(|| vec![self.pending.inputs.clone(); w], |c| c.to_vec())
                });
            }
        }
        let mut values = vec![];
        self.pending.cells.clear();
        for (key, cells) in keys {
            values.extend(key);
            self.pending.cells.extend(cells);
        }
        Ok((Value::Array(values), Shape::OrderedSet(width)))
    }

    // A lookup constrains the element type even on a miss. This updates
    // interpreter metadata only, so it also works for immutable bindings.
    pub(super) fn infer_set_width(&mut self, name: &str, width: usize, s: Span) -> Result<()> {
        match self.variable(name, s)?.shape {
            Shape::OrderedSet(0) => {
                let var = self.frames[self.base..]
                    .iter_mut()
                    .rev()
                    .find_map(|f| f.vars.get_mut(name))
                    .unwrap();
                var.shape = Shape::OrderedSet(width);
                Ok(())
            }
            Shape::OrderedSet(w) if w == width => Ok(()),
            _ => Err(err(s, "BTreeSet のキーの型が一致しません")),
        }
    }

    pub(super) fn set_method(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        mut width: usize,
        unwrap: bool,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let op = m.method.to_string();
        let arg = m.args.len();
        let invalid = || err(s, "この BTreeSet 操作または引数には対応していません");
        let pop = matches!(op.as_str(), "pop_first" | "pop_last");
        if op == "len" && arg == 0 && !unwrap {
            return Ok(Some(Value::Int(
                (self.array(name, s)?.len() / width.max(1)) as i128,
            )));
        }
        let write = pop || matches!(op.as_str(), "insert" | "remove");
        if write {
            self.writable(name, s)?;
        }
        let (row, inputs) = match (op.as_str(), arg) {
            ("pop_first" | "pop_last", 0) => (vec![], Inputs::default()),
            ("insert" | "get" | "contains" | "remove", 1)
                if (op == "get" || !unwrap)
                    && (op == "insert" || matches!(m.args[0], Expr::Reference(_))) =>
            {
                let pair = self.address_inputs(|vm| vm.set_key(&m.args[0], width))?;
                width = pair.0.len();
                self.infer_set_width(name, width, s)?;
                pair
            }
            _ => return Err(invalid()),
        };
        // Evaluate the argument before locating the cell, since it may call a function.
        let data = self.array(name, s)?;
        let pos = if pop {
            if op == "pop_last" {
                data.len().saturating_sub(width)
            } else {
                0
            }
        } else {
            data.chunks_exact(width)
                .take_while(|x| *x < row.as_slice())
                .count()
                * width
        };
        let found = pos < data.len() && (pop || data[pos..pos + width] == row);
        if op == "contains" {
            self.note(name, None);
            return Ok(Some(Value::Bool(found)));
        }
        if pop || op == "get" {
            if !found {
                if unwrap {
                    return Err(err(s, "集合の要素が見つかりません"));
                }
                self.note(name, None);
                return Ok(Some(Value::Optional(None)));
            }
            let mut key = Vec::with_capacity(width);
            let mut cells = Vec::new();
            for index in pos..pos + width {
                let value = self.array(name, s)?[index];
                self.emit_with_address(
                    s,
                    Action::ArrayRead {
                        name: name.into(),
                        index,
                        value,
                    },
                    Some(inputs.clone()),
                )?;
                cells.push(vec![Origin {
                    step: self.events.len(),
                    ..Default::default()
                }]);
                key.push(value);
            }
            if width > 1 {
                self.pending.cells = cells;
            }
            if pop {
                let outer = std::mem::take(&mut self.pending);
                self.change_set(name, pos, width, None, s)?;
                self.pending = outer;
            }
            return Ok(Some(match (unwrap, width) {
                (true, 1) => Value::Int(key[0]),
                (true, _) => Value::Array(key),
                (false, 1) => Value::Optional(Some(key[0])),
                (false, _) => Value::SomeTuple(key),
            }));
        }
        let insert = op == "insert";
        if insert == found {
            return Ok(Some(Value::Bool(false)));
        }
        self.change_set(name, pos, width, insert.then_some((row, inputs)), s)?;
        Ok(Some(Value::Bool(true)))
    }

    fn change_set(
        &mut self,
        name: &str,
        pos: usize,
        width: usize,
        insert: Option<(Vec<i128>, Inputs)>,
        s: Span,
    ) -> Result<()> {
        self.note(name, None);
        self.capture_row(name);
        let mut cells = std::mem::take(&mut self.pending.cells);
        let var = self.writable(name, s)?;
        let Value::Array(data) = &mut var.value else {
            unreachable!()
        };
        let trace = cells.len() == data.len();
        if let Some((key, inputs)) = insert {
            if data.len() + width > MAX_ARRAY {
                return Err(err(s, "集合が大きすぎます"));
            }
            var.shape = Shape::OrderedSet(width);
            data.splice(pos..pos, key);
            if trace {
                cells.splice(pos..pos, key_cells(inputs, width));
            }
        } else {
            data.drain(pos..pos + width);
            if trace {
                cells.drain(pos..pos + width);
            }
        }
        let value = Value::Array(data.clone());
        self.pending.cells = cells;
        self.emit(
            s,
            Action::VariableChanged {
                name: name.into(),
                value,
            },
        )
    }
}

fn key_cells(inputs: Inputs, width: usize) -> Vec<Vec<Origin>> {
    if inputs.cells.len() == width {
        inputs.cells
    } else {
        vec![inputs.inputs; width]
    }
}
