use super::*;
use syn::ExprMethodCall;

impl Machine<'_> {
    fn rows_fixed(&self, name: &str) -> bool {
        self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(name))
            .is_some_and(|f| f.fixed_rows.contains(name))
    }
    pub(super) fn fixed_inner(&self, expr: &Expr) -> bool {
        let row = match expr {
            Expr::Paren(p) => return self.fixed_inner(&p.expr),
            Expr::Path(_) => return ident(expr).is_ok_and(|n| self.rows_fixed(&n)),
            Expr::MethodCall(m) if m.method == "clone" => return self.fixed_inner(&m.receiver),
            Expr::Macro(m) if m.mac.path.is_ident("vec") => {
                let tokens =
                    proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.mac.tokens.clone());
                let Ok(a) = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(tokens).into())
                else {
                    return false;
                };
                return self.fixed_inner(&a);
            }
            Expr::Array(a) => a.elems.first(),
            Expr::Repeat(r) => Some(&*r.expr),
            _ => None,
        };
        row.is_some_and(|r| {
            matches!(r, Expr::Array(_) | Expr::Repeat(_))
                || ident(r).is_ok_and(|n| self.variable(&n, r.span()).is_ok_and(|v| v.fixed))
        })
    }
    // vec![vec![]; n] starts with numeric storage but no inferred cell type.
    pub(super) fn infer_empty_row(&mut self, name: &str, shape: &Shape, s: Span) -> Result<()> {
        let inferred = match shape {
            Shape::Bools => RowKind::Bools,
            Shape::Chars => RowKind::Chars,
            _ => return Ok(()),
        };
        if self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(name))
            .is_some_and(|f| f.integer_types.contains_key(name))
        {
            return Ok(());
        }
        let v = self.writable(name, s)?;
        if let (Shape::Segments(kind @ RowKind::Numbers, _), Value::Array(all)) =
            (&mut v.shape, &v.value)
        {
            if all.is_empty() {
                *kind = inferred;
            }
        }
        Ok(())
    }
    pub(super) fn append_row(
        &mut self,
        name: &str,
        row: Vec<i128>,
        shape: Shape,
        source: &Expr,
        s: Span,
    ) -> Result<()> {
        let mut next = match shape {
            Shape::Plain | Shape::Reference => RowKind::Numbers,
            Shape::Bools => RowKind::Bools,
            Shape::Chars => RowKind::Chars,
            _ => return Err(err(s, "行の要素型を確認してください")),
        };
        let cap = self.array_limit();
        if self.profile.is_none() {
            if let Some(path) = flow::binding_source(source) {
                self.capture_row(&ident(path)?);
            }
            let mut appended = std::mem::take(&mut self.pending.cells);
            if appended.len() != row.len() {
                appended = vec![self.pending.inputs.clone(); row.len()]
            }
            self.capture_row(name);
            self.pending.cells.extend(appended);
        }
        self.infer_empty_row(name, &shape, s)?;
        let v = self.writable(name, s)?;
        if v.fixed {
            return Err(err(s, "固定長配列の行は追加できません"));
        }
        if let Value::Matrix { data, cols } = &v.value {
            let kind = match v.shape {
                Shape::Chars => RowKind::Chars,
                Shape::Bools => RowKind::Bools,
                Shape::Plain => RowKind::Numbers,
                _ => return Err(err(s, "行の要素型が一致しません")),
            };
            if *cols == 0 || data.len() / cols >= MAX_ARRAY || data.len() + row.len() > cap {
                return Err(err(s, "行数または要素数が上限を超えました"));
            }
            v.shape = Shape::Segments(kind, (0..=data.len() / cols).map(|i| i * cols).collect());
            v.value = Value::Array(data.clone());
        }
        if v.shape == Shape::Plain && matches!(&v.value,Value::Array(a) if a.is_empty()) {
            v.shape = Shape::Segments(next, vec![0]);
        }
        let (Shape::Segments(kind, offsets), Value::Array(data)) = (&mut v.shape, &mut v.value)
        else {
            return Err(err(s, "可変長の行が必要です"));
        };
        if row.is_empty()
            && shape == Shape::Plain
            && matches!(*kind, RowKind::Chars | RowKind::Bools)
        {
            next = *kind;
        }
        if *kind != next || data.len() + row.len() > cap || offsets.len() > MAX_ARRAY {
            return Err(err(s, "行の要素型または配列の上限を確認してください"));
        }
        data.extend(row);
        offsets.push(data.len());
        let value = v.value.clone();
        self.note(name, None);
        self.emit(
            s,
            Action::VariableChanged {
                name: name.to_owned(),
                value,
            },
        )
    }
    pub(super) fn replace_row(
        &mut self,
        name: &str,
        i: usize,
        row: Vec<i128>,
        s: Span,
    ) -> Result<()> {
        let (range, len) = self.row_bounds(name, i, s)?;
        if row.len() > range.len() && len - range.len() + row.len() > self.array_limit() {
            return Err(err(s, "配列の要素数が上限を超えました"));
        }
        // The snapshot replaces one row. Cells outside that row keep their original writers.
        if self.profile.is_none() {
            let mut replacement = std::mem::take(&mut self.pending.cells);
            if replacement.len() != row.len() {
                replacement = vec![self.pending.inputs.clone(); row.len()]
            }
            self.capture_row(name);
            if self.pending.cells.len() == len {
                self.pending.cells.splice(range.clone(), replacement);
            }
        }
        let fixed = self.rows_fixed(name);
        let v = self.writable(name, s)?;
        if let Value::Matrix { data, cols } = &v.value {
            if row.len() != range.len() && !fixed {
                let kind = match v.shape {
                    Shape::Plain => RowKind::Numbers,
                    Shape::Chars => RowKind::Chars,
                    Shape::Bools => RowKind::Bools,
                    _ => return Err(err(s, "可変長の行が必要です")),
                };
                let n = data.len() / cols;
                if n > MAX_ARRAY || data.len() > MAX_ARRAY {
                    return Err(err(s, "可変長の行は8,192要素までです"));
                }
                v.shape = Shape::Segments(kind, (0..=n).map(|i| i * cols).collect());
                v.value = Value::Array(data.clone());
            }
        }
        match (&mut v.shape, &mut v.value) {
            (Shape::Segments(_, offsets), Value::Array(data)) => {
                for pos in &mut offsets[i + 1..] {
                    *pos = *pos - range.len() + row.len();
                }
                data.splice(range, row);
            }
            (_, Value::Matrix { data, .. }) if row.len() == range.len() => {
                data[range].copy_from_slice(&row)
            }
            _ => return Err(err(s, "行の長さを確認してください")),
        }
        let value = v.value.clone();
        self.emit(
            s,
            Action::VariableChanged {
                name: name.to_owned(),
                value,
            },
        )
    }
    pub(super) fn row_operation(
        &mut self,
        m: &ExprMethodCall,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let unwrap = m.method == "unwrap" && m.args.is_empty();
        let call = if unwrap {
            let Expr::MethodCall(c) = &*m.receiver else {
                return Ok(None);
            };
            if c.method != "pop" {
                return Ok(None);
            }
            c
        } else {
            m
        };
        let Expr::Index(r) = &*call.receiver else {
            return Ok(None);
        };
        let Ok(name) = ident(&r.expr) else {
            return Ok(None);
        };
        let op = call.method.to_string();
        if matches!(&*r.index, Expr::Range(_))
            || self.segment_name(&r.expr).is_none()
            || !matches!(
                op.as_str(),
                "pop"
                    | "insert"
                    | "contains"
                    | "clone"
                    | "to_vec"
                    | "reverse"
                    | "sort"
                    | "sort_unstable"
                    | "sort_by"
                    | "sort_by_key"
                    | "is_empty"
            )
        {
            return Ok(None);
        }
        if matches!(
            self.variable(&name, s)?.shape,
            Shape::Segments(RowKind::Weighted | RowKind::Text, _)
        ) {
            return Ok(None);
        }
        let i = self.index(&r.index)?;
        if op == "is_empty" && call.args.is_empty() {
            let empty = self.row_bounds(&name, i, s)?.0.is_empty();
            self.note(&name, None);
            return Ok(Some(Value::Bool(empty)));
        }
        let mut kind = self.row_kind(&name, s)?;
        let cell = |kind: &Shape, v: Value| match (kind, v) {
            (Shape::Chars, Value::Character(c)) => Ok(c as i128),
            (Shape::Bools, Value::Bool(b)) => Ok(i128::from(b)),
            (Shape::Plain, Value::Int(x)) => Ok(x),
            _ => Err(err(s, "行の要素型が一致しません")),
        };
        if op == "contains" && call.args.len() == 1 {
            // Read only the cells actually searched. The scalar consumes their
            // origins directly, rather than inheriting a copy's per-cell map.
            let (range, _) = self.row_bounds(&name, i, s)?;
            let arg = composite::inner(&call.args[0]);
            let hint = self.element_hint(&name, arg);
            let needle = cell(&kind, self.eval_with_hint(arg, hint.as_deref())?)?;
            if range.is_empty() {
                self.note(&name, None);
            }
            for index in range {
                if self.iter_read(&name, index, s)? == needle {
                    return Ok(Some(Value::Bool(true)));
                }
            }
            return Ok(Some(Value::Bool(false)));
        }
        // A pop has two outputs: the new row and the removed scalar.
        let mut popped = (op == "pop").then(|| std::mem::take(&mut self.pending));
        let Value::Array(mut data) = self.read_segment(&name, i, s)? else {
            return Ok(None);
        };
        // tuple_row already captured rectangular copies. Segmented copies need
        // just this row's writer indices, even if the aggregate inputs were capped.
        let rectangular_copy = matches!(op.as_str(), "clone" | "to_vec")
            && matches!(self.variable(&name, s)?.value, Value::Matrix { .. });
        if self.profile.is_none() && !rectangular_copy {
            let (range, _) = self.row_bounds(&name, i, s)?;
            self.capture_row_range(&name, range);
        }
        let mut result = Value::Optional(None);
        match (op.as_str(), call.args.len()) {
            ("clone" | "to_vec", 0) => {
                if let Some(dest) = shape {
                    *dest = kind;
                }
                return Ok(Some(Value::Array(data)));
            }
            ("pop", 0) => {
                let value = data.pop();
                if let (Some(out), Some(origins)) = (&mut popped, self.pending.cells.pop()) {
                    for origin in origins {
                        flow::add_input(&mut out.inputs, &mut out.partial, origin);
                    }
                }
                if unwrap {
                    let x = value.ok_or_else(|| err(s, "空の行から取り出せません"))?;
                    result = match kind {
                        Shape::Chars => eval::character(x, s)?,
                        Shape::Bools => Value::Bool(x != 0),
                        _ => Value::Int(x),
                    };
                } else {
                    if let Some(out) = shape {
                        *out = match kind {
                            Shape::Chars => Shape::CharOption,
                            Shape::Bools => Shape::BoolOption,
                            _ => Shape::Plain,
                        }
                    }
                    result = Value::Optional(value);
                }
            }
            ("insert", 2) => {
                let j = self.index(&call.args[0])?;
                if j > data.len() {
                    return Err(err(s, "行の挿入位置が範囲外です"));
                }
                let mut cells = std::mem::take(&mut self.pending.cells);
                let hint = self.element_hint(&name, &call.args[1]);
                // The existing row and the insertion index may already have
                // exhausted the aggregate input budget. Capture this cell separately.
                let (item, source) =
                    self.address_inputs(|vm| vm.eval_with_hint(&call.args[1], hint.as_deref()))?;
                if kind == Shape::Plain && data.is_empty() {
                    let inferred = match item {
                        Value::Bool(_) => Shape::Bools,
                        Value::Character(_) => Shape::Chars,
                        _ => Shape::Plain,
                    };
                    self.infer_empty_row(&name, &inferred, s)?;
                    kind = self.row_kind(&name, s)?;
                }
                data.insert(j, cell(&kind, item)?);
                if j <= cells.len() {
                    cells.insert(j, source.inputs);
                }
                self.pending.cells = cells;
            }
            ("reverse", 0) => {
                data.reverse();
                self.pending.cells.reverse();
            }
            ("sort" | "sort_unstable", 0) => {
                if self.pending.cells.len() == data.len() {
                    let mut pairs: Vec<_> = data
                        .into_iter()
                        .zip(std::mem::take(&mut self.pending.cells))
                        .collect();
                    pairs.sort_by_key(|p| p.0);
                    (data, self.pending.cells) = pairs.into_iter().unzip();
                } else {
                    data.sort_unstable();
                }
            }
            ("sort_by" | "sort_by_key", 1) => {
                let temp = format!("__av_row_{}", self.sequence);
                let id = syn::Ident::new(&temp, s);
                self.sequence += 1;
                self.frames.push(Frame {
                    id: self.sequence,
                    ..Default::default()
                });
                self.declare(
                    temp.clone(),
                    Variable {
                        shape: kind,
                        value: Value::Array(data),
                        mutable: true,
                        fixed: false,
                    },
                    s,
                )?;
                let mut sort = call.clone();
                *sort.receiver = syn::parse_quote_spanned!(s=>#id);
                self.custom_sort(&sort)?;
                data = self.array(&temp, s)?.clone();
                self.capture_row(&temp);
                self.leave_binding(s)?;
            }
            _ => return Err(err(s, "行の操作の引数を確認してください")),
        }
        self.replace_row(&name, i, data, s)?;
        if let Some(out) = popped {
            self.pending = out;
        }
        Ok(Some(result))
    }
    pub(super) fn sort_rows(&mut self, name: &str, s: Span) -> Result<()> {
        if self.profile.is_none() {
            self.capture_row(name);
        }
        let mut cells = std::mem::take(&mut self.pending.cells);
        let v = self.writable(name, s)?;
        let (data, mut ranges, mut offsets) = match (&mut v.shape, &mut v.value) {
            (Shape::Segments(k, off), Value::Array(data)) if *k != RowKind::Weighted => {
                let ranges = off.windows(2).map(|r| r[0]..r[1]).collect::<Vec<_>>();
                (data, ranges, Some(off))
            }
            (Shape::Plain | Shape::Chars | Shape::Bools, Value::Matrix { data, cols })
                if *cols > 0 =>
            {
                let ranges = (0..data.len())
                    .step_by(*cols)
                    .map(|start| start..start + *cols)
                    .collect::<Vec<_>>();
                (data, ranges, None)
            }
            _ => return Err(err(s, "行のソートに対応していない型です")),
        };
        ranges.sort_by(|a, b| data[a.clone()].cmp(&data[b.clone()]));
        let mut sorted = Vec::with_capacity(data.len());
        let mut origins = Vec::with_capacity(cells.len());
        for (i, row) in ranges.into_iter().enumerate() {
            sorted.extend_from_slice(&data[row.clone()]);
            if !cells.is_empty() {
                origins.extend(cells[row].iter_mut().map(std::mem::take))
            }
            if let Some(off) = &mut offsets {
                off[i + 1] = sorted.len();
            }
        }
        *data = sorted;
        let value = v.value.clone();
        self.pending.cells = origins;
        self.emit(
            s,
            Action::VariableChanged {
                name: name.to_owned(),
                value,
            },
        )
    }
}
