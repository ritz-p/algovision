use super::*;

// Matrix coordinates are checked separately and flattened only for trace deltas.
impl Machine<'_> {
    pub fn cell(&mut self, i: &syn::ExprIndex) -> Result<(String, usize)> {
        let s = i.span();
        if let Expr::Index(row) = &*i.expr {
            if let Expr::Index(plane) = &*row.expr {
                let name = ident(&plane.expr)?;
                let d = self.index(&plane.index)?;
                let r = self.index(&row.index)?;
                let c = self.index(&i.index)?;
                let v = self.variable(&name, s)?;
                if let (Shape::Cube(h, w, _), Value::Matrix { data, cols }) = (&v.shape, &v.value) {
                    if d < data.len() / cols && r < *h && c < *w {
                        return Ok((name, d * cols + r * w + c));
                    }
                }
                return Err(err(s, "三次元配列の添字または次元を確認してください"));
            }
            let name = ident(&row.expr)?;
            if matches!(self.variable(&name, s)?.shape, Shape::Cube(..)) {
                return Err(err(s, "三つの添字を指定してください"));
            }
            if matches!(self.variable(&name, s)?.shape, Shape::Tree(_)) {
                return Err(err(s, "再帰構造体はフィールドを指定してください"));
            }
            let r = self.index(&row.index)?;
            let c = self.index(&i.index)?;
            if let Shape::Segments(kind, offsets) = &self.variable(&name, s)?.shape {
                if *kind == RowKind::Weighted {
                    return Err(err(
                        s,
                        "重み付きの辺は for &(to, cost) で読み取ってください",
                    ));
                }
                if *kind == RowKind::Text {
                    return Err(err(s, "String は整数で添字参照できません"));
                }
                let range = segments::bounds(offsets, r, s)?;
                if c >= range.len() {
                    return Err(err(s, "行の範囲外です"));
                }
                return Ok((name, range.start + c));
            }
            if let Value::Matrix { data, cols } = &self.variable(&name, s)?.value {
                if r >= data.len() / cols || c >= *cols {
                    return Err(err(s, format!("添字 [{r}][{c}] は二次元配列の範囲外です")));
                }
                return Ok((name, r * cols + c));
            }
            return Err(err(s, "二次元配列が必要です"));
        }
        let name = ident(&i.expr)?;
        match &self.variable(&name, s)?.shape {
            Shape::Map | Shape::RefKeyMap | Shape::OrderedMap => {
                let key = self.map_key(&i.index)?;
                let idx = self
                    .map_index(&name, key, s)?
                    .ok_or_else(|| err(s, "キーが見つかりません"))?;
                return Ok((name, idx));
            }
            Shape::Segments(..) => return Err(err(s, "行全体への代入は未対応です")),
            Shape::TupleDeque(_)
            | Shape::TupleVec(_)
            | Shape::RefTupleItems(_)
            | Shape::Heap
            | Shape::MinPairs
            | Shape::MinChars
            | Shape::MinRefChars
            | Shape::FirstReverse
            | Shape::MinScalar
            | Shape::RangeCursor(_)
            | Shape::OrderedSet(_)
            | Shape::Set
            | Shape::RefTuple(_)
            | Shape::Tuple(_)
            | Shape::Record(_) => return Err(err(s, "フィールド名を指定してください")),
            _ => (),
        }
        let index = self.index(&i.index)?;
        self.array(&name, s)?;
        Ok((name, index))
    }

    // A row copied into a matrix needs the writers at the time of the copy.
    // Limit this expansion to array elements rather than every array read.
    fn eval_element(
        &mut self,
        expr: &Expr,
        shape: &mut Shape,
        hint: Option<&str>,
    ) -> Result<Value> {
        if let Expr::Paren(p) = expr {
            return self.eval_element(&p.expr, shape, hint);
        }
        if let Expr::Struct(_) = expr {
            return Ok(self.initializer(expr)?.0);
        }
        if let Expr::Tuple(t) = expr {
            let (value, kind) = self.tuple_value(t)?;
            *shape = if kind == Shape::Composite {
                kind
            } else {
                Shape::Tuples
            };
            return Ok(value);
        }
        let before = self.events.len();
        let (value, kind) = self.eval_shaped_with_hint(expr, hint)?;
        if kind == Shape::CharOption {
            return composite::stored_char_option(value, expr.span());
        }
        if let Value::Bool(b) = value {
            *shape = Shape::Bools;
            return Ok(Value::Int(b.into()));
        }
        if let Value::Character(c) = value {
            *shape = Shape::Chars;
            return Ok(Value::Int(c as i128));
        }
        if matches!(value, Value::Matrix { .. }) && !matches!(kind, Shape::Plain | Shape::Bools) {
            return Err(err(
                expr.span(),
                "三次元配列は整数の矩形行列から作成してください",
            ));
        }
        match kind {
            Shape::Composite | Shape::Bools | Shape::Chars => *shape = kind,
            Shape::Tuple(_) | Shape::RefTuple(_) => *shape = Shape::Tuples,
            _ => (),
        }
        if let Value::Array(row) | Value::Matrix { data: row, .. } = &value {
            if let Some(source) = flow::binding_source(expr) {
                self.capture_row(&ident(source)?);
            } else if matches!(expr, Expr::Call(_)) {
                // A return may be followed by mutable argument write-backs.
                // The call records the actual return in the caller's inputs.
                if let Some(&returned) = self.pending.inputs.last().filter(|o| o.step > before) {
                    self.pending.cells = (0..row.len())
                        .map(|index| {
                            vec![Origin {
                                index: Some(index),
                                ..returned
                            }]
                        })
                        .collect();
                }
            }
        }
        Ok(value)
    }

    pub fn list<'a>(&mut self, items: impl Iterator<Item = &'a Expr>, s: Span) -> Result<Value> {
        self.list_shaped(items, s, None, None)
    }
    pub fn list_shaped<'a>(
        &mut self,
        items: impl Iterator<Item = &'a Expr>,
        s: Span,
        shape: Option<&mut Shape>,
        hint: Option<&str>,
    ) -> Result<Value> {
        let mut typed = vec![];
        let mut total = 0;
        let mut element_kind = None;
        let mut values = vec![];
        let mut width = None;
        let mut cells = vec![];
        for expr in items {
            let outer = std::mem::take(&mut self.pending);
            let mut kind = Shape::Plain;
            let value = self.eval_element(expr, &mut kind, hint)?;
            if matches!(
                value,
                Value::Text(_) | Value::Optional(_) | Value::Float(_) | Value::Composite(_)
            ) {
                kind = Shape::Composite;
            }
            if matches!(kind, Shape::Chars | Shape::Bools) && shape.is_none() {
                return Err(err(s, "整数が必要です"));
            }
            if element_kind.as_ref().is_some_and(|prev| prev != &kind) {
                return Err(err(s, "整数・真偽値・文字は混在できません"));
            }
            let is_typed = kind == Shape::Composite;
            element_kind = Some(kind);
            let inputs = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&inputs);
            if is_typed {
                total += composite::cells(&value);
                if total > self.array_limit()
                    || typed
                        .first()
                        .is_some_and(|v| !composite::same_kind(v, &value))
                {
                    return Err(err(s, "複合配列の上限または要素型を確認してください"));
                }
                typed.push(value);
                continue;
            }
            match value {
                Value::Int(n) if width.is_none() => {
                    values.push(n);
                    cells.push(inputs.inputs)
                }
                Value::Array(row)
                    if !row.is_empty() && width.map_or(values.is_empty(), |w| w == row.len()) =>
                {
                    width = Some(row.len());
                    if inputs.cells.len() == row.len() {
                        cells.extend(inputs.cells)
                    } else {
                        cells.extend(vec![inputs.inputs; row.len()])
                    }
                    values.extend(row)
                }
                _ => {
                    return Err(err(
                        expr.span(),
                        "同じ長さの空でない整数行、または整数を並べてください",
                    ))
                }
            }
            if values.len() > self.array_limit() {
                return Err(err(
                    s,
                    format!("配列は合計 {} 要素までです", self.array_limit()),
                ));
            }
        }
        if cells.iter().any(|c| !c.is_empty()) {
            self.pending.cells = cells
        }
        if let (Some(dest), Some(kind)) = (shape, element_kind) {
            *dest = kind;
        }
        if !typed.is_empty() {
            return Ok(composite::group(Form::Vector, typed));
        }
        Ok(match width {
            Some(cols) => Value::Matrix { data: values, cols },
            None => Value::Array(values),
        })
    }
    pub fn repeat(
        &mut self,
        r: &syn::ExprRepeat,
        shape: Option<&mut Shape>,
        hint: Option<&str>,
    ) -> Result<Value> {
        if matches!(&*r.expr,Expr::Path(p) if p.path.is_ident("None"))
            || matches!(&*r.expr,Expr::Call(c) if matches!(&*c.func,Expr::Path(p) if matches!(input::path(&p.path).as_str(),"HashSet::new"|"std::collections::HashSet::new"|"HashMap::new"|"std::collections::HashMap::new"|"BTreeSet::new"|"std::collections::BTreeSet::new"|"Some")))
        {
            let v = self.typed_value(&r.expr)?;
            let n = self.index(&r.len)?;
            if n > self.array_limit() / composite::cells(&v) {
                return Err(err(r.span(), "配列の上限を超えました"));
            }
            if let Some(out) = shape {
                *out = Shape::Composite;
            }
            return Ok(composite::group(Form::Vector, vec![v; n]));
        }
        let mut kind = Shape::Plain;
        let v = self.eval_element(&r.expr, &mut kind, hint)?;
        if let Value::Matrix { data, cols } = v {
            let n = self.index(&r.len)?;
            if !matches!(kind, Shape::Plain | Shape::Bools)
                || cols == 0
                || data.is_empty()
                || n > self.array_limit() / data.len()
            {
                return Err(err(
                    r.span(),
                    format!(
                        "三次元配列は空でない整数の行列で合計 {} 要素までです",
                        self.array_label()
                    ),
                ));
            }
            let Some(dest) = shape else {
                return Err(err(r.span(), "三次元配列は変数に束縛してください"));
            };
            *dest = Shape::Cube(data.len() / cols, cols, kind == Shape::Bools);
            if self.pending.cells.len() == data.len() {
                self.pending.cells = self
                    .pending
                    .cells
                    .iter()
                    .cycle()
                    .take(n * data.len())
                    .cloned()
                    .collect();
            }
            return Ok(Value::Matrix {
                cols: data.len(),
                data: data.repeat(n),
            });
        }
        if kind == Shape::Composite {
            let n = self.index(&r.len)?;
            if n > self.array_limit() / composite::cells(&v) {
                return Err(err(r.span(), "複合配列の上限を超えました"));
            }
            if let Some(out) = shape {
                *out = Shape::Composite;
            }
            return Ok(composite::group(Form::Vector, vec![v; n]));
        }
        let limit = if matches!(kind, Shape::Plain | Shape::Bools) {
            self.repeat_limit()
        } else {
            self.array_limit()
        };
        if let Some(dest) = shape {
            *dest = kind;
        } else if kind == Shape::Chars {
            return Err(err(r.span(), "文字配列が必要です"));
        }
        let n = self.index(&r.len)?;
        match v {
            Value::Int(x) if n <= limit => Ok(Value::Array(vec![x; n])),
            Value::Array(row) if !row.is_empty() && n <= limit / row.len() => {
                if self.pending.cells.len() == row.len() {
                    self.pending.cells = self
                        .pending
                        .cells
                        .iter()
                        .cycle()
                        .take(n * row.len())
                        .cloned()
                        .collect();
                }
                Ok(Value::Matrix {
                    data: row.repeat(n),
                    cols: row.len(),
                })
            }
            Value::Array(row) if row.is_empty() => {
                Err(err(r.span(), "空の行の繰り返しには対応していません"))
            }
            Value::Int(_) | Value::Array(_) => Err(err(
                r.span(),
                format!(
                    "配列は合計 {} 要素までです",
                    if limit == 2_500_000 {
                        "2,500,000"
                    } else {
                        self.array_label()
                    }
                ),
            )),
            _ => Err(err(
                r.span(),
                "この要素型の繰り返しには対応していません。型ごとに配列を分けてください",
            )),
        }
    }
    pub fn length(&mut self, e: &Expr) -> Result<Value> {
        let s = e.span();
        let n = if let Expr::Index(row) = e {
            if let Expr::Index(plane) = &*row.expr {
                let d = self.index(&plane.index)?;
                let r = self.index(&row.index)?;
                let v = self.variable(&ident(&plane.expr)?, s)?;
                if let (Shape::Cube(h, w, _), Value::Matrix { data, cols }) = (&v.shape, &v.value) {
                    if d < data.len() / cols && r < *h {
                        return Ok(Value::Int(*w as i128));
                    }
                }
                return Err(err(s, "三次元配列の行が見つかりません"));
            }
            let r = self.index(&row.index)?;
            self.note(&ident(&row.expr)?, None);
            let var = self.variable(&ident(&row.expr)?, s)?;
            if let Shape::Segments(kind, offsets) = &var.shape {
                let range = segments::bounds(offsets, r, s)?;
                let len = if *kind == RowKind::Weighted {
                    range.len() / 2
                } else if *kind == RowKind::Text {
                    segments::text(&self.array(&ident(&row.expr)?, s)?[range]).len()
                } else {
                    range.len()
                };
                return Ok(Value::Int(len as i128));
            }
            match &var.value {
                Value::Matrix { data, cols } if r < data.len() / cols => {
                    if let Shape::Cube(h, _, _) = var.shape {
                        h
                    } else {
                        *cols
                    }
                }
                _ => return Err(err(s, "二次元配列の行が見つかりません")),
            }
        } else {
            self.note(&ident(e)?, None);
            let var = self.variable(&ident(e)?, s)?;
            if let Shape::Segments(_, offsets) = &var.shape {
                return Ok(Value::Int((offsets.len() - 1) as i128));
            }
            match &var.value {
                Value::Text(t) => t.len(),
                Value::Array(a) => a.len() / var.shape.tuple_width().unwrap_or(1),
                Value::Matrix { data, cols } => data.len() / cols,
                _ => return Err(err(s, "配列が必要です")),
            }
        };
        Ok(Value::Int(n as i128))
    }
    pub fn remove(&mut self, m: &syn::ExprMethodCall) -> Result<Value> {
        let s = m.span();
        let name = ident(&m.receiver)?;
        if m.args.len() != 1 {
            return Err(err(s, "remove には添字を 1 つ指定してください"));
        }
        if self.variable(&name, s)?.shape.is_deque() {
            return Err(err(
                s,
                "キューには pop_front または pop_back を使ってください",
            ));
        }
        if matches!(self.variable(&name, s)?.shape, Shape::Segments(..)) {
            return Err(err(
                s,
                "可変長配列や文字列配列の行を remove で削除する操作は未対応です",
            ));
        }
        let (index, address) = self.address_inputs(|vm| vm.index(&m.args[0]))?;
        let var = self.writable(&name, s)?;
        match &mut var.value {
            Value::Array(a) if !var.fixed => {
                if let Shape::TupleVec(width) = var.shape {
                    if index >= a.len() / width {
                        return Err(err(s, "タプルの削除位置が範囲外です"));
                    }
                    let removed = a.drain(index * width..(index + 1) * width).collect();
                    let value = Value::Array(a.clone());
                    self.note(&name, None);
                    self.emit_with_address(
                        s,
                        Action::VariableChanged { name, value },
                        Some(address),
                    )?;
                    return Ok(Value::Array(removed));
                }
                if index >= a.len() {
                    return Err(err(s, "削除位置が配列の範囲外です"));
                }
                let value = a.remove(index);
                let removed = if var.shape == Shape::Chars {
                    eval::character(value, s)?
                } else {
                    Value::Int(value)
                };
                self.emit_with_address(
                    s,
                    Action::ArrayRemove { name, index, value },
                    Some(address),
                )?;
                Ok(removed)
            }
            _ => Err(err(s, "remove は一次元 Vec 専用です")),
        }
    }
}
