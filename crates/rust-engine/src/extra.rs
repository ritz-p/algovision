use super::*;
use deque::TupleItem;
use std::collections::BinaryHeap;

pub(super) struct Iteration {
    pub name: String,
    pub indices: Vec<usize>,
    pub indexed: bool,
    pub borrowed: bool,
    // Indices are absolute cell positions inside one row, not row ordinals.
    pub row_cells: bool,
}

impl Machine<'_> {
    pub(super) fn extra_method(
        &mut self,
        m: &syn::ExprMethodCall,
        n: &str,
        shape: Shape,
        unwrap: bool,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let invalid = || err(s, "このコレクションでは使用できない操作です");
        let op = m.method.to_string();
        self.note(n, None);
        if op == "len" && m.args.is_empty() && !unwrap {
            return Ok(Some(Value::Int(self.array(n, s)?.len() as i128)));
        }
        if shape == Shape::Heap && op == "peek" && m.args.is_empty() {
            let Some(&value) = self.array(n, s)?.first() else {
                if unwrap {
                    return Err(err(s, "空のヒープです"));
                }
                return Ok(Some(Value::Optional(None)));
            };
            self.emit(
                s,
                Action::ArrayRead {
                    name: n.into(),
                    index: 0,
                    value,
                },
            )?;
            return Ok(Some(if unwrap {
                Value::Int(value)
            } else {
                Value::Optional(Some(value))
            }));
        }
        let arg = match (op.as_str(), m.args.len(), unwrap) {
            ("insert", 1, false) if shape == Shape::Set => {
                let key = self.typed_value(&m.args[0])?;
                if let Value::Int(k) = key {
                    k
                } else {
                    self.start_composite(n, Form::Set, vec![key], s)?;
                    return Ok(Some(Value::Bool(true)));
                }
            }
            ("push" | "insert", 1, false) => self.integer(&m.args[0])?,
            ("contains" | "remove", 1, false) if shape == Shape::Set => {
                let key = self.key_ref(&m.args[0])?;
                match self.typed_value(key)? {
                    Value::Int(k) => k,
                    _ if self.array(n, s)?.is_empty() => {
                        if op == "remove" {
                            self.writable(n, s)?;
                        }
                        return Ok(Some(Value::Bool(false)));
                    }
                    _ => return Err(invalid()),
                }
            }
            ("pop", 0, _) => 0,
            _ => return Err(invalid()),
        };
        if shape == Shape::Set && op == "contains" {
            return Ok(Some(Value::Bool(self.array(n, s)?.contains(&arg))));
        }
        let Value::Array(a) = &mut self.writable(n, s)?.value else {
            return Err(invalid());
        };
        let result = if shape == Shape::Heap {
            let mut heap = BinaryHeap::from(std::mem::take(a));
            let result = match op.as_str() {
                "push" if heap.len() < MAX_ARRAY => {
                    heap.push(arg);
                    None
                }
                "pop" => {
                    let value = heap.pop();
                    if unwrap && value.is_none() {
                        return Err(err(s, "空のヒープです"));
                    }
                    value.filter(|_| unwrap).map(Value::Int)
                }
                _ => return Err(invalid()),
            };
            *a = heap.into_vec();
            result
        } else {
            let i = a.iter().position(|&x| x == arg);
            match (op.as_str(), i) {
                ("insert", None) if a.len() < MAX_ARRAY => {
                    a.push(arg);
                }
                ("remove", Some(j)) => {
                    a.remove(j);
                }
                ("insert", Some(_)) | ("remove", None) => return Ok(Some(Value::Bool(false))),
                _ => return Err(invalid()),
            }
            Some(Value::Bool(true))
        };
        let value = Value::Array(a.clone());
        self.emit(
            s,
            Action::VariableChanged {
                name: n.into(),
                value,
            },
        )?;
        Ok(result)
    }
    pub(super) fn unpack(&mut self, t: &syn::PatTuple, values: &[i128]) -> Result<()> {
        self.unpack_items(t, values, false)
    }
    pub(super) fn unpack_items(
        &mut self,
        t: &syn::PatTuple,
        values: &[i128],
        borrowed: bool,
    ) -> Result<()> {
        self.unpack_pattern(
            t,
            values,
            if borrowed {
                TupleItem::Borrowed
            } else {
                TupleItem::Owned
            },
            true,
        )
    }
    pub(super) fn unpack_pattern(
        &mut self,
        t: &syn::PatTuple,
        values: &[i128],
        mode: TupleItem,
        allow_shadowing: bool,
    ) -> Result<()> {
        if t.elems.len() != values.len() {
            return Err(err(t.span(), "タプルの要素数が一致しません"));
        }
        let cells = std::mem::take(&mut self.pending.cells);
        let mut names = std::collections::HashSet::new();
        for (i, (pat, &v)) in t.elems.iter().zip(values).enumerate() {
            if matches!(pat, Pat::Wild(_)) {
                continue;
            }
            let p = if let Pat::Reference(r) = pat {
                &*r.pat
            } else {
                pat
            };
            let (name, mutable) = binding(p)?;
            if !names.insert(name.clone()) {
                return Err(err(pat.span(), "同じパターンに同名の変数を指定できません"));
            }
            if let Some(inputs) = cells.get(i) {
                self.pending.inputs = inputs.clone()
            }
            let borrowed = match mode {
                TupleItem::Owned => false,
                TupleItem::Counts { borrowed, widths } => {
                    if let Some(ty) = widths[i] {
                        self.frames
                            .last_mut()
                            .unwrap()
                            .integer_types
                            .insert(name.clone(), ty);
                    }
                    borrowed[i]
                }
                TupleItem::Borrowed | TupleItem::MapEntry => true,
            };
            let shared = borrowed && matches!(pat, Pat::Ident(_));
            let variable = Variable {
                shape: if shared {
                    Shape::Reference
                } else {
                    Shape::Plain
                },
                mutable: mutable && !shared,
                value: Value::Int(v),
                fixed: false,
            };
            if allow_shadowing {
                self.bind_local(name, variable, pat.span())?;
            } else {
                self.declare(name, variable, pat.span())?;
            }
        }
        Ok(())
    }
    // Keep the original index for ArrayRead, including reverse iteration.
    pub(super) fn iterator(&mut self, e: &Expr) -> Result<Iteration> {
        self.iteration(e, false)
    }
    fn split_enumerate(e: &Expr) -> (&Expr, bool) {
        match e {
            Expr::MethodCall(m) if m.method == "enumerate" && m.args.is_empty() => {
                (&m.receiver, true)
            }
            _ => (e, false),
        }
    }
    // Numeric pipelines must not treat character codes or tuple fields as integers.
    pub(super) fn iteration(&mut self, e: &Expr, allow_non_numeric: bool) -> Result<Iteration> {
        let (mut current, indexed) = Self::split_enumerate(e);
        let mut borrowed = false;
        let mut copied = false;
        let mut adapters = Vec::new();
        while let Expr::MethodCall(m) = current {
            if matches!(m.method.to_string().as_str(), "take" | "skip" | "step_by")
                && m.args.len() == 1
            {
                adapters.push(m);
                current = &m.receiver;
                continue;
            }
            if !m.args.is_empty() {
                return Err(err(e.span(), "反復の引数は未対応です"));
            }
            current = &m.receiver;
            match m.method.to_string().as_str() {
                "rev" => adapters.push(m),
                "copied" | "cloned" => copied = true,
                "iter" | "into_iter" => {
                    borrowed = m.method == "iter";
                    break;
                }
                _ => return Err(err(e.span(), "対応していないイテレータです")),
            }
        }
        if let Expr::Reference(r) = current {
            borrowed = true;
            current = &r.expr;
        }
        let mut bounds = None;
        if let Expr::Index(i) = current {
            if let Expr::Range(range) = &*i.index {
                current = &i.expr;
                let lo = range
                    .start
                    .as_deref()
                    .map(|x| self.index(x))
                    .transpose()?
                    .unwrap_or(0);
                let hi = range
                    .end
                    .as_deref()
                    .map(|x| self.index(x))
                    .transpose()?
                    .map(|x| {
                        x.saturating_add(usize::from(matches!(
                            range.limits,
                            syn::RangeLimits::Closed(_)
                        )))
                    });
                bounds = Some((lo, hi));
            }
        }
        let resolve = |vm: &mut Self| -> Result<Vec<(String, usize)>> {
            adapters
                .into_iter()
                .rev()
                .map(|m| {
                    let count = match m.args.first() {
                        Some(e) => vm.index(e)?,
                        None => 0,
                    };
                    if m.method == "step_by" && count == 0 {
                        return Err(err(e.span(), "刻み幅は正数です"));
                    }
                    Ok((m.method.to_string(), count))
                })
                .collect()
        };
        // Slice indices are relative to the selected row. Trace reads use absolute indices.
        let sliced = |range: std::ops::Range<usize>| {
            let (lo, end) = bounds.unwrap_or((0, None));
            let hi = end.unwrap_or(range.len());
            if lo > hi || hi > range.len() {
                return Err(err(e.span(), "スライスの範囲外です"));
            }
            Ok(range.start + lo..range.start + hi)
        };
        if allow_non_numeric {
            if let Expr::Index(row) = current {
                let n = ident(&row.expr)?;
                if matches!(self.row_kind(&n, e.span())?, Shape::Chars | Shape::Bools) {
                    let i = self.index(&row.index)?;
                    let (range, _) = self.row_bounds(&n, i, e.span())?;
                    let indices = apply_adapters(sliced(range)?, resolve(self)?);
                    return Ok(Iteration {
                        name: n,
                        indices,
                        indexed,
                        borrowed: borrowed && !copied,
                        row_cells: true,
                    });
                }
            }
        }
        let n = ident(current)?;
        let source = self.variable(&n, e.span())?;
        let kind = &source.shape;
        if *kind == Shape::Reference && matches!(source.value, Value::Array(_)) {
            borrowed = true;
        }
        let typed_cells = matches!(
            (&source.shape, &source.value),
            (
                Shape::Chars | Shape::RefCharItems | Shape::Bools,
                Value::Array(_)
            )
        );
        if !(allow_non_numeric
            && (kind.tuple_width().is_some()
                || typed_cells
                || matches!(&source.value,Value::Composite(c) if matches!(c.form, Form::Vector | Form::Queue)))
            || matches!(
                kind,
                Shape::Plain
                    | Shape::RefItems
                    | Shape::EmptyDeque
                    | Shape::Deque
                    | Shape::Pairs
                    | Shape::Reference
                    | Shape::Tuples
            ))
        {
            return Err(err(e.span(), "配列またはキューが必要です"));
        }
        let len = match &source.value {
            Value::Composite(c) => c.items.len(),
            Value::Array(data) if kind.tuple_width().is_some() => {
                data.len() / kind.tuple_width().unwrap_or(1)
            }
            Value::Matrix { data, cols } if *kind == Shape::Tuples => data.len() / cols,
            Value::Matrix { cols: 2, data } => data.len() / 2,
            _ => self.array(&n, e.span())?.len(),
        };
        let borrowed = (borrowed && !copied) || (kind.borrowed_items() && (borrowed || !copied));
        let indices = apply_adapters(sliced(0..len)?, resolve(self)?);
        Ok(Iteration {
            name: n,
            indices,
            indexed,
            borrowed,
            row_cells: false,
        })
    }
    pub(super) fn iter_read(&mut self, n: &str, index: usize, s: Span) -> Result<i128> {
        let (Value::Array(data) | Value::Matrix { data, .. }) = &self.variable(n, s)?.value else {
            return Err(err(s, "配列が必要です"));
        };
        let value = *data
            .get(index)
            .ok_or_else(|| err(s, "反復中に長さが変わりました"))?;
        self.emit(
            s,
            Action::ArrayRead {
                name: n.into(),
                index,
                value,
            },
        )?;
        Ok(value)
    }
    pub(super) fn tuple_row(&mut self, name: &str, row: usize, s: Span) -> Result<Vec<i128>> {
        let Value::Matrix { data, cols } = &self.variable(name, s)?.value else {
            return Err(err(s, "タプル配列が必要です"));
        };
        if row >= data.len() / cols {
            return Err(err(s, "タプル配列の範囲外です"));
        }
        let start = row * cols;
        let items = data[start..start + cols].to_vec();
        let mut cells = vec![];
        for (i, &value) in items.iter().enumerate() {
            self.emit(
                s,
                Action::ArrayRead {
                    name: name.into(),
                    index: start + i,
                    value,
                },
            )?;
            cells.push(std::mem::take(&mut self.pending.inputs));
        }
        self.pending.cells = cells;
        Ok(items)
    }
    pub(super) fn iterate(&mut self, f: &syn::ExprForLoop) -> Result<()> {
        if let Expr::MethodCall(m) = &*f.expr {
            if matches!(
                m.method.to_string().as_str(),
                "permutations" | "combinations"
            ) {
                self.enumerate_rows(m, Some(f))?;
                return Ok(());
            }
        }
        let (source, indexed) = Self::split_enumerate(&f.expr);
        if let Expr::MethodCall(it) = source {
            if it.method == "iter" && it.args.is_empty() {
                if let Expr::Array(literal) = &*it.receiver {
                    if literal.elems.iter().all(|e| matches!(e, Expr::Tuple(_))) {
                        let mut widths = vec![];
                        for e in &literal.elems {
                            if let Some(types) = self.tuple_widths(e) {
                                if widths.is_empty() {
                                    widths = types
                                } else {
                                    for (slot, ty) in widths.iter_mut().zip(types) {
                                        if slot.is_none() {
                                            *slot = ty
                                        }
                                    }
                                }
                            }
                        }
                        let mut rows = Vec::new();
                        let mut budget = self.array_limit();
                        for e in &literal.elems {
                            self.pending = flow::expression(e);
                            let (Value::Array(row), Shape::Tuple(_)) =
                                self.local_tuple(e, Some(&widths))?
                            else {
                                return Err(err(e.span(), "整数タプルが必要です"));
                            };
                            budget = budget
                                .checked_sub(row.len())
                                .ok_or_else(|| err(e.span(), "配列が長すぎます"))?;
                            rows.push((row, std::mem::take(&mut self.pending)));
                        }
                        self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
                        for (j, (row, inputs)) in rows.into_iter().enumerate() {
                            self.pending = inputs;
                            self.emit(f.span(), Action::LoopIteration)?;
                            self.typed_tuple_body(
                                &f.pat,
                                row,
                                &f.body,
                                indexed.then_some(j),
                                TupleItem::Borrowed,
                                &widths,
                            )?;
                            if self.end_iteration() {
                                break;
                            }
                        }
                        return Ok(());
                    }
                }
            }
        }
        if let Expr::MethodCall(m) = source {
            if m.method == "permutations" && indexed {
                self.enumerate_rows(m, Some(f))?;
                return Ok(());
            }
            if m.method == "counts" && m.args.is_empty() && !indexed {
                let (data, kind) = self.count_items(m)?;
                let mode = TupleItem::Counts {
                    borrowed: [kind == Shape::RefKeyMap, false],
                    widths: [
                        self.number_type(&m.receiver),
                        scalars::IntType::named("usize"),
                    ],
                };
                self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
                for p in data.as_chunks::<2>().0 {
                    self.emit(f.span(), Action::LoopIteration)?;
                    self.tuple_body(&f.pat, p.to_vec(), &f.body, None, mode)?;
                    if self.end_iteration() {
                        break;
                    }
                }
                return Ok(());
            }
            if (m.method == "unique"
                || m.method == "sorted"
                || m.method == "dedup"
                || m.method == "flatten")
                && m.args.is_empty()
            {
                if m.method == "unique"
                    && matches!(&*m.receiver,Expr::MethodCall(p) if p.method=="permutations")
                {
                    self.enumerate_rows(m, Some(f))?;
                    return Ok(());
                }
                let mut root = source;
                let mut unique = false;
                while let Expr::MethodCall(op) = root {
                    if !matches!(op.method.to_string().as_str(), "unique" | "dedup")
                        || !op.args.is_empty()
                    {
                        break;
                    }
                    unique |= op.method == "unique";
                    root = &op.receiver;
                }
                if !matches!(root,Expr::MethodCall(op) if op.method=="sorted") {
                    let terminal: syn::ExprMethodCall =
                        syn::parse_quote_spanned!(source.span()=> #root.count());
                    self.pipeline_loop(
                        &terminal,
                        None,
                        None,
                        Some((
                            f,
                            indexed,
                            if unique {
                                "unique"
                            } else if m.method == "dedup" {
                                "dedup"
                            } else {
                                "flatten"
                            },
                        )),
                        None,
                    )?;
                    return Ok(());
                }
                let (values, kind) = self.adapter_values(source)?;
                let borrowed = kind.borrowed_items();
                self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
                for (i, x) in values.into_iter().enumerate() {
                    self.emit(f.span(), Action::LoopIteration)?;
                    let item = if kind.char_items() {
                        eval::character(x, f.span())?
                    } else {
                        Value::Int(x)
                    };
                    self.scalar_body(f, item, indexed.then_some(i), borrowed)?;
                    if self.end_iteration() {
                        break;
                    }
                }
                return Ok(());
            }
        }
        if let Expr::MethodCall(m) = source {
            if m.method == "iter_mut" && m.args.is_empty() {
                return self.mutable_items(&m.receiver, &f.pat, &f.body, indexed, false);
            }
            if m.method == "rev" && m.args.is_empty() {
                if let Expr::MethodCall(c) = &*m.receiver {
                    if c.method == "chars" {
                        return self.character_loop(f, c, indexed, true);
                    }
                }
            }
        }
        if let Expr::Reference(r) = source {
            if r.mutability.is_some() {
                return self.mutable_items(&r.expr, &f.pat, &f.body, indexed, false);
            }
        }
        if let Some(w) = self.window_source(source)? {
            return self.window_loop(w, f, indexed);
        }
        if self.composite_loop(f, source, indexed)? {
            return Ok(());
        }
        if let Some(range) = self.chars_range(source)? {
            self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
            let inputs = self.pending.clone();
            for (j, x) in range.enumerate() {
                self.pending = inputs.clone();
                self.emit(f.span(), Action::LoopIteration)?;
                self.scalar_body(f, Value::Character(x), indexed.then_some(j), false)?;
                if self.end_iteration() {
                    break;
                }
            }
            return Ok(());
        }
        if let Some(range) = self.integer_range(source)? {
            let inputs = self.pending.clone();
            self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
            for (j, x) in range.enumerate() {
                self.pending = inputs.clone();
                self.emit(f.span(), Action::LoopIteration)?;
                self.scalar_body(f, Value::Int(x), indexed.then_some(j), false)?;
                if self.end_iteration() {
                    break;
                }
            }
            return Ok(());
        }
        if let Some(items) = self.ordered_items(source)? {
            let kind = &self.variable(&items.name, f.span())?.shape;
            let mode = match (kind, self.tuple_widths(source).as_deref()) {
                (Shape::Map | Shape::RefKeyMap, Some([key, count])) => TupleItem::Counts {
                    borrowed: [items.borrowed || *kind == Shape::RefKeyMap, items.borrowed],
                    widths: [*key, *count],
                },
                _ if !items.borrowed => TupleItem::Owned,
                (Shape::OrderedSet(_), _) => TupleItem::Borrowed,
                _ => TupleItem::MapEntry,
            };
            self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
            for (i, range) in items.rows.into_iter().enumerate() {
                self.pending = Inputs::default();
                self.emit(f.span(), Action::LoopIteration)?;
                let row = self.read_ordered_row(&items.name, range, f.span())?;
                let ordinal = indexed.then_some(i);
                if row.len() == 1 {
                    self.scalar_body(f, Value::Int(row[0]), ordinal, items.borrowed)?;
                } else {
                    self.tuple_body(&f.pat, row, &f.body, ordinal, mode)?;
                }
                if self.end_iteration() {
                    break;
                }
            }
            return Ok(());
        }
        if let Expr::MethodCall(m) = source {
            if m.method == "chars" {
                return self.character_loop(f, m, indexed, false);
            }
        }
        if !indexed {
            if let Some(p) = self.pairs(&f.expr)? {
                return self.pair_loop(f, p);
            }
        }
        if let Some((name, row)) = self.row_iterator(source)? {
            return self.adjacency_loop(f, &name, row, indexed);
        }
        if let Some(name) = self.segment_iterator(source) {
            return self.segment_loop(f, &name, indexed);
        }
        if self.is_lines(&f.expr) {
            return self.lines_loop(&f.pat, &f.body, f.span(), false);
        }
        if let Expr::MethodCall(m) = &*f.expr {
            if self.is_lines(&m.receiver)
                && ((m.method == "flatten" && m.args.is_empty())
                    || (m.method == "map_while"
                        && m.args.len() == 1
                        && matches!(&m.args[0],Expr::Path(p) if input::path(&p.path)=="Result::ok")))
            {
                return self.lines_loop(&f.pat, &f.body, f.span(), true);
            }
        }
        let mut cur = &*f.expr;
        let mut tail = vec![];
        while let Expr::MethodCall(c) = cur {
            if !matches!(c.method.to_string().as_str(), "take" | "skip") || c.args.len() != 1 {
                break;
            }
            tail.push(c);
            cur = &c.receiver;
        }
        let after_enum = !tail.is_empty() && Self::split_enumerate(cur).1;
        let Iteration {
            name,
            indices,
            indexed,
            borrowed,
            row_cells,
        } = self.iteration(if after_enum { cur } else { &f.expr }, true)?;
        let (mut start, mut end) = (0usize, indices.len());
        if after_enum {
            for stage in tail.into_iter().rev() {
                let n = self.index(&stage.args[0])?;
                if stage.method == "skip" {
                    start = start.saturating_add(n).min(end)
                } else {
                    end = end.min(start.saturating_add(n))
                }
            }
        }
        let cell_kind = self.row_kind(&name, f.span())?;
        let s = f.span();
        let mode = if borrowed {
            TupleItem::Borrowed
        } else {
            TupleItem::Owned
        };
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for (j, i) in indices.into_iter().enumerate().take(end).skip(start) {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            if self.variable(&name, s)?.shape.tuple_width().is_some() {
                let values = self.sequence_tuple(&name, i, s)?;
                self.tuple_body(&f.pat, values, &f.body, indexed.then_some(j), mode)?;
            } else if !row_cells && matches!(self.variable(&name, s)?.value, Value::Matrix { .. }) {
                let values = self.tuple_row(&name, i, s)?;
                self.tuple_body(&f.pat, values, &f.body, indexed.then_some(j), mode)?;
            } else {
                let v = self.iter_read(&name, i, s)?;
                let value = if cell_kind == Shape::Chars {
                    eval::character(v, s)?
                } else if cell_kind == Shape::Bools {
                    Value::Bool(v != 0)
                } else {
                    Value::Int(v)
                };
                self.scalar_body(f, value, indexed.then_some(j), borrowed)?;
            }
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn reduce(&mut self, m: &syn::ExprMethodCall) -> Result<Value> {
        if let Some((name, row)) = self.row_iterator(&m.receiver)? {
            let range = self.row_bounds(&name, row, m.span())?.0;
            if m.method == "count" || range.is_empty() {
                self.note(&name, None);
            }
            if m.method == "count" {
                return Ok(Value::Int(
                    (range.len()
                        / if self.row_kind(&name, m.span())? == Shape::Pairs {
                            2
                        } else {
                            1
                        }) as i128,
                ));
            }
            if self.row_kind(&name, m.span())? != Shape::Plain {
                return Err(err(m.span(), "整数の行が必要です"));
            }
            let mut sum = 0i128;
            for i in range {
                sum += self.iter_read(&name, i, m.span())?;
                if !(MIN_INT..=MAX_INT).contains(&sum) {
                    return Err(err(m.span(), "合計が整数の範囲を超えました"));
                }
            }
            return Ok(Value::Int(sum));
        }
        let Iteration {
            name,
            indices,
            indexed,
            ..
        } = self.iteration(&m.receiver, m.method == "count")?;
        self.note(&name, None);
        if m.method == "count" {
            return Ok(Value::Int(indices.len() as i128));
        }
        if indexed || matches!(self.variable(&name, m.span())?.value, Value::Matrix { .. }) {
            return Err(err(m.span(), "タプル・行の合計は未対応です"));
        }
        let mut sum = 0i128;
        for i in indices {
            sum += self.iter_read(&name, i, m.span())?;
            if !(MIN_INT..=MAX_INT).contains(&sum) {
                return Err(err(m.span(), "合計が整数の範囲を超えました"));
            }
        }
        Ok(Value::Int(sum))
    }
}

fn apply_adapters(range: std::ops::Range<usize>, adapters: Vec<(String, usize)>) -> Vec<usize> {
    let mut indices: Vec<_> = range.collect();
    for (kind, k) in adapters {
        match kind.as_str() {
            "rev" => indices.reverse(),
            "take" => indices.truncate(k),
            "skip" => {
                indices.drain(..k.min(indices.len()));
            }
            _ => indices = indices.into_iter().step_by(k).collect(),
        }
    }
    indices
}
