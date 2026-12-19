use super::*;
use std::cmp::Ordering;
use syn::{ExprClosure, ExprMethodCall};

fn closure(e: &Expr, n: usize) -> Result<&ExprClosure> {
    match e {
        Expr::Closure(c) if c.inputs.len() == n && c.asyncness.is_none() => Ok(c),
        _ => Err(err(e.span(), format!("引数 {n} 個のクロージャが必要です"))),
    }
}
fn inner(e: &Expr) -> &Expr {
    if let Expr::Reference(r) = e {
        &r.expr
    } else {
        e
    }
}

impl Machine<'_> {
    fn bind_row(&mut self, pat: &Pat, row: &[i128], kind: &Shape) -> Result<()> {
        if matches!(kind, Shape::Bools | Shape::Chars) && !matches!(pat, Pat::Wild(_)) {
            let shape = if matches!(pat, Pat::Reference(_)) {
                Shape::Plain
            } else {
                Shape::Reference
            };
            let value = if *kind == Shape::Bools {
                Value::Bool(row[0] != 0)
            } else {
                eval::character(row[0], pat.span())?
            };
            return self.push_shaped_item(pat, value, shape);
        }
        self.bind_elements(pat, row, false, true)
    }
    pub(super) fn bind_elements(
        &mut self,
        pat: &Pat,
        row: &[i128],
        tuple: bool,
        borrowed: bool,
    ) -> Result<()> {
        let by_ref = borrowed && !matches!(pat, Pat::Reference(_));
        let p = if let Pat::Reference(r) = pat {
            &*r.pat
        } else {
            pat
        };
        if matches!(p, Pat::Wild(_)) {
            self.sequence += 1;
            self.frames.push(Frame {
                id: self.sequence,
                ..Default::default()
            });
            return Ok(());
        }
        if let Pat::Tuple(t) = p {
            self.sequence += 1;
            self.frames.push(Frame {
                id: self.sequence,
                ..Default::default()
            });
            self.unpack_items(t, row, by_ref)
        } else if !tuple && row.len() == 1 {
            self.push_shaped_item(
                pat,
                Value::Int(row[0]),
                if matches!(pat, Pat::Reference(_)) {
                    Shape::Plain
                } else {
                    Shape::Reference
                },
            )
        } else {
            let layout = if tuple && by_ref {
                Shape::RefTuple(row.len())
            } else {
                Shape::Tuple(row.len())
            };
            self.push_shaped_item(pat, Value::Array(row.to_vec()), layout)
        }
    }
    fn cmp_expr(&mut self, e: &Expr) -> Result<Ordering> {
        if let Expr::MethodCall(c) = e {
            if c.method == "cmp" && c.args.len() == 1 {
                let a = self.initializer(&c.receiver)?;
                let b = self.initializer(inner(&c.args[0]))?;
                return match (a, b) {
                    ((Value::Text(a), _), (Value::Text(b), _)) => Ok(a.cmp(&b)),
                    ((Value::Character(a), _), (Value::Character(b), _)) => Ok(a.cmp(&b)),
                    ((Value::Bool(a), _), (Value::Bool(b), _)) => Ok(a.cmp(&b)),
                    ((Value::Int(a), _), (Value::Int(b), _)) => Ok(a.cmp(&b)),
                    ((Value::Array(a), Shape::Tuple(n)), (Value::Array(b), Shape::Tuple(m)))
                        if n == m =>
                    {
                        Ok(a.cmp(&b))
                    }
                    _ => Err(err(
                        e.span(),
                        "cmp には文字同士、整数同士または同じ長さの整数タプルが必要です",
                    )),
                };
            }
            if c.method == "reverse" && c.args.is_empty() {
                return self.cmp_expr(&c.receiver).map(Ordering::reverse);
            }
            if c.method == "then_with" && c.args.len() == 1 {
                let next = closure(&c.args[0], 0)?;
                let first = self.cmp_expr(&c.receiver)?;
                return if first == Ordering::Equal {
                    self.cmp_expr(&next.body)
                } else {
                    Ok(first)
                };
            }
            if c.method == "then" && c.args.len() == 1 {
                let first = self.cmp_expr(&c.receiver)?;
                return Ok(first.then(self.cmp_expr(&c.args[0])?));
            }
        }
        Err(err(e.span(), "比較には a.cmp(b) を使用してください"))
    }
    fn row_key(&mut self, e: &Expr) -> Result<Vec<i128>> {
        let mut keys = vec![];
        if let Expr::Tuple(t) = e {
            for part in &t.elems {
                keys.extend(self.row_key(part)?);
            }
            return Ok(keys);
        }
        if let Expr::Call(c) = e {
            if c.args.len() == 1
                && matches!(&*c.func,Expr::Path(p) if p.path.segments.last().is_some_and(|x|x.ident=="Reverse"))
            {
                keys = self.row_key(&c.args[0])?;
                for x in &mut keys {
                    *x = !*x;
                }
                return Ok(keys);
            }
        }
        keys.push(match self.eval(e)? {
            Value::Character(c) => c as i128,
            Value::Bool(b) => i128::from(b),
            v => eval::int(v, e.span())?,
        });
        Ok(keys)
    }
    fn sort_inputs(&mut self, name: &str, row: &[i128], i: usize, s: Span) -> Result<Inputs> {
        self.pending = Inputs::default();
        let mut cells = Vec::new();
        for (k, &value) in row.iter().enumerate() {
            self.emit(
                s,
                Action::ArrayRead {
                    name: name.to_owned(),
                    index: i * row.len() + k,
                    value,
                },
            )?;
            cells.push(vec![Origin {
                step: self.events.len(),
                ..Default::default()
            }]);
        }
        let mut inputs = std::mem::take(&mut self.pending);
        if row.len() > 1 {
            inputs.cells = cells;
        }
        Ok(inputs)
    }
    pub(super) fn custom_sort(&mut self, m: &ExprMethodCall) -> Result<()> {
        let s = m.span();
        let name = ident(&m.receiver)?;
        let keys = m.method.to_string().ends_with("_key");
        let natural = matches!(m.method.to_string().as_str(), "sort" | "sort_unstable");
        let comparator = if natural && m.args.is_empty() {
            None
        } else {
            let [arg] = m.args.iter().collect::<Vec<_>>()[..] else {
                return Err(err(s, "クロージャが必要です"));
            };
            Some(closure(arg, if keys { 1 } else { 2 })?)
        };
        let var = self.writable(&name, s)?;
        if let Value::Composite(c) = &var.value {
            if c.form != Form::Vector || keys {
                return Err(err(s, "複合配列には sort_by を使用してください"));
            }
            let cmp = comparator.ok_or_else(|| err(s, "比較クロージャが必要です"))?;
            let mut items = c.items.clone();
            for i in 1..items.len() {
                let (mut lo, mut hi) = (0, i);
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    self.note(&name, None);
                    self.push_shaped_item(&cmp.inputs[0], items[i].clone(), Shape::Reference)?;
                    self.push_shaped_item(&cmp.inputs[1], items[mid].clone(), Shape::Reference)?;
                    let less = self.cmp_expr(&cmp.body)? == Ordering::Less;
                    self.leave_binding(s)?;
                    self.leave_binding(s)?;
                    if less {
                        hi = mid
                    } else {
                        lo = mid + 1
                    }
                }
                items[lo..=i].rotate_right(1);
            }
            self.composite_mut(&name, s)?.items = items;
            return self.commit_composite(&name, s);
        }
        let kind = var.shape.clone();
        let (data, width) = match (&var.value, &var.shape) {
            (Value::Array(a), Shape::Plain | Shape::Reference | Shape::Bools | Shape::Chars) => {
                (a, 1)
            }
            (Value::Array(a), Shape::TupleVec(w)) => (a, *w),
            (Value::Matrix { data, cols }, Shape::Tuples | Shape::Pairs | Shape::Plain) => {
                (data, *cols)
            }
            _ => return Err(err(s, "整数、文字またはタプルの配列が必要です")),
        };
        let rows: Vec<_> = data.chunks(width).map(<[i128]>::to_vec).collect();
        let mut order = Vec::with_capacity(rows.len());
        if let Some(c) = comparator {
            if keys {
                let mut decorated = Vec::new();
                for (i, row) in rows.iter().enumerate() {
                    self.pending = self.sort_inputs(&name, row, i, s)?;
                    self.bind_row(&c.inputs[0], row, &kind)?;
                    decorated.push((self.row_key(&c.body)?, i));
                    self.leave_binding(s)?;
                }
                decorated.sort();
                order.extend(decorated.into_iter().map(|(_, i)| i));
            } else {
                // A fallible comparator must stop immediately on a diagnostic or step limit.
                for (i, row) in rows.iter().enumerate() {
                    let (mut lo, mut hi) = (0, order.len());
                    while lo < hi {
                        let mid = (lo + hi) / 2;
                        let first = self.sort_inputs(&name, row, i, s)?;
                        let second = self.sort_inputs(&name, &rows[order[mid]], order[mid], s)?;
                        self.pending = first;
                        self.bind_row(&c.inputs[0], row, &kind)?;
                        self.pending = second;
                        self.bind_row(&c.inputs[1], &rows[order[mid]], &kind)?;
                        let less = self.cmp_expr(&c.body)? == Ordering::Less;
                        self.leave_binding(s)?;
                        self.leave_binding(s)?;
                        if less {
                            hi = mid;
                        } else {
                            lo = mid + 1;
                        }
                    }
                    order.insert(lo, i);
                }
            }
        } else {
            order.extend(0..rows.len());
            order.sort_by(|&a, &b| rows[a].cmp(&rows[b]));
        }
        for i in 0..order.len() {
            let mut current = i;
            while order[current] != i {
                let next = std::mem::replace(&mut order[current], current);
                for k in 0..width {
                    let left = current * width + k;
                    let right = next * width + k;
                    let (Value::Array(a) | Value::Matrix { data: a, .. }) =
                        &mut self.writable(&name, s)?.value
                    else {
                        return Err(err(s, "配列が必要です"));
                    };
                    if a.len() != rows.len() * width {
                        return Err(err(s, "ソート中に配列の長さが変更されました"));
                    }
                    a.swap(left, right);
                    self.emit(
                        s,
                        Action::ArraySwap {
                            name: name.clone(),
                            left,
                            right,
                        },
                    )?;
                }
                current = next;
            }
            order[current] = current;
        }
        Ok(())
    }
    pub(super) fn search(&mut self, m: &ExprMethodCall) -> Result<Value> {
        let s = m.span();
        let name = ident(&m.receiver)?;
        let partition = m.method == "partition_point";
        let key = m.method == "binary_search_by_key";
        if m.args.len() != 1 + usize::from(key) {
            return Err(err(s, "探索引数を確認してください"));
        }
        let kind = self.variable(&name, s)?.shape.clone();
        let chars = kind == Shape::Chars;
        let target = if key || m.method == "binary_search" {
            let needle = inner(&m.args[0]);
            let value = self.eval(needle)?;
            let char_key = matches!(value, Value::Character(_));
            if !key && char_key != chars {
                return Err(err(needle.span(), "検索値と配列の要素型が一致しません"));
            }
            let code = match value {
                Value::Character(ch) => ch as i128,
                v => eval::int(v, needle.span())?,
            };
            Some((code, char_key))
        } else {
            None
        };
        let c = if m.method == "binary_search" {
            None
        } else {
            Some(closure(&m.args[usize::from(key)], 1)?)
        };
        let var = self.variable(&name, s)?;
        let (len, matrix, width) = match (&var.value, &var.shape) {
            (Value::Array(a), Shape::Plain | Shape::Reference | Shape::Chars) => {
                (a.len(), false, 1)
            }
            (Value::Array(a), Shape::TupleVec(w)) if c.is_some() => (a.len() / w, false, *w),
            (Value::Matrix { data, cols }, Shape::Pairs | Shape::Tuples | Shape::Plain)
                if c.is_some() =>
            {
                (data.len() / cols, true, *cols)
            }
            _ => {
                return Err(err(
                    s,
                    "探索には整列した整数、文字またはタプル配列が必要です",
                ))
            }
        };
        let (mut lo, mut hi) = (0, len);
        while lo < hi {
            let mid = (lo + hi) / 2;
            // Only this probe's reads belong to the closure argument. Keep the
            // target and earlier comparisons on the enclosing search expression.
            let outer = std::mem::take(&mut self.pending);
            let row = if matrix {
                self.tuple_row(&name, mid, s)?
            } else if width == 1 {
                vec![self.iter_read(&name, mid, s)?]
            } else {
                self.sequence_tuple(&name, mid, s)?
            };
            let cmp = if let Some(c) = c {
                self.bind_row(&c.inputs[0], &row, &kind)?;
                let cmp = if partition {
                    let matches = self.condition(&c.body)?;
                    self.add_origin(Origin {
                        step: self.events.len(),
                        ..Default::default()
                    });
                    if matches {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    }
                } else if let Some((x, char_key)) = target {
                    self.scalar_code(&c.body, char_key)?.cmp(&x)
                } else {
                    self.cmp_expr(&c.body)?
                };
                self.leave_binding(s)?;
                cmp
            } else {
                row[0].cmp(&target.unwrap().0)
            };
            let probe = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&probe);
            match cmp {
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
                Ordering::Equal => return Ok(Value::Outcome(Ok(mid as i128))),
            }
        }
        Ok(if partition {
            Value::Int(lo as i128)
        } else {
            Value::Outcome(Err(lo as i128))
        })
    }

    pub(super) fn enumerate_rows(
        &mut self,
        m: &ExprMethodCall,
        f: Option<&syn::ExprForLoop>,
    ) -> Result<i128> {
        let s = m.span();
        let unique = m.method == "unique";
        let m = if unique {
            let Expr::MethodCall(p) = &*m.receiver else {
                return Err(err(s, "permutations が必要です"));
            };
            p
        } else {
            m
        };
        let indexed =
            f.is_some_and(|f| matches!(&*f.expr,Expr::MethodCall(c) if c.method=="enumerate"));
        let mut chars = false;
        let mut base = &*m.receiver;
        while let Expr::Paren(p) = base {
            base = &p.expr;
        }
        let mut borrowed = false;
        let mut reads = Vec::new();
        let mut range_inputs = Inputs::default();
        let values = if let Expr::Range(r) = base {
            let (Some(start), Some(end)) = (&r.start, &r.end) else {
                return Err(err(s, "有限の範囲を指定してください"));
            };
            let a = self.integer(start)?;
            let b = self.integer(end)?;
            range_inputs.inputs.clone_from(&self.pending.inputs);
            range_inputs.partial = self.pending.partial;
            let mut values = vec![];
            for x in a..=b {
                if x == b && matches!(r.limits, syn::RangeLimits::HalfOpen(_)) {
                    break;
                }
                if values.len() >= MAX_ARRAY {
                    return Err(err(s, "列挙元は 8,192 要素までです"));
                }
                values.push(x);
            }
            values
        } else {
            if let Expr::MethodCall(c) = base {
                if c.method == "chars" && c.args.is_empty() {
                    chars = true;
                    let data = self
                        .chars(c)?
                        .chars()
                        .map(|ch| ch as i128)
                        .collect::<Vec<_>>();
                    if data.len() > MAX_ARRAY {
                        return Err(err(s, "列挙元は 8,192 要素までです"));
                    }
                    range_inputs = self.pending.clone();
                    data
                } else {
                    self.permutation_values(
                        base,
                        s,
                        f.is_some(),
                        &mut borrowed,
                        &mut chars,
                        &mut reads,
                    )?
                }
            } else {
                self.permutation_values(
                    base,
                    s,
                    f.is_some(),
                    &mut borrowed,
                    &mut chars,
                    &mut reads,
                )?
            }
        };
        self.enumeration_body(
            m,
            f,
            Selection {
                values,
                range_inputs,
                reads,
                unique,
                indexed,
                chars,
                borrowed,
            },
        )
    }
    fn permutation_values(
        &mut self,
        base: &Expr,
        s: Span,
        body: bool,
        borrowed: &mut bool,
        chars: &mut bool,
        reads: &mut Vec<Origin>,
    ) -> Result<Vec<i128>> {
        let it = self.iteration(base, true)?;
        *borrowed = it.borrowed;
        *chars = self.variable(&it.name, s)?.shape.char_items();
        if it.indexed
            || it.indices.len() > MAX_ARRAY
            || !matches!(
                self.variable(&it.name, s)?.shape,
                Shape::Plain
                    | Shape::Reference
                    | Shape::Chars
                    | Shape::RefCharItems
                    | Shape::RefItems
            )
        {
            return Err(err(s, "列挙には整数配列または文字配列が必要です"));
        }
        let mut values = Vec::with_capacity(it.indices.len());
        for i in it.indices {
            values.push(self.iter_read(&it.name, i, s)?);
            if body && self.profile.is_none() {
                reads.push(Origin {
                    step: self.events.len(),
                    ..Default::default()
                });
            }
        }
        Ok(values)
    }
    fn enumeration_body(
        &mut self,
        m: &ExprMethodCall,
        f: Option<&syn::ExprForLoop>,
        selection: Selection,
    ) -> Result<i128> {
        let Selection {
            values,
            range_inputs,
            reads,
            unique,
            indexed,
            chars,
            borrowed,
        } = selection;
        let s = m.span();
        let mut seen = std::collections::HashSet::new();
        let n = values.len();
        let permutations = m.method == "permutations";
        let item_type = self.number_type(&m.receiver);
        let k = match m.args.len() {
            1 => self.index(&m.args[0])?,
            _ => return Err(err(s, "選ぶ個数を指定してください")),
        };
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        if k > n {
            return Ok(0);
        }
        let mut indices: Vec<_> = (0..k).collect();
        let mut used = vec![false; n];
        used[..k].fill(true);
        let mut count = 0;
        loop {
            self.emit(s, Action::LoopIteration)?;
            if !unique || seen.insert(indices.iter().map(|&i| values[i]).collect::<Vec<_>>()) {
                if seen.len().saturating_mul(k.max(1)) > 400000 {
                    return Err(err(s, "重複除去の上限を超えました"));
                }
                count += 1;
                if let Some(f) = f {
                    let bind = !matches!(*f.pat, Pat::Wild(_));
                    if bind {
                        // The loop body may leave unrelated inputs behind. Rebuild
                        // each row in selection order, even for duplicate values.
                        self.pending = range_inputs.clone();
                        if !reads.is_empty() {
                            for &i in &indices {
                                self.add_origin(reads[i]);
                                self.pending.cells.push(vec![reads[i]]);
                            }
                        }
                        let row = indices.iter().map(|&i| values[i]).collect();
                        let pat = self.start_item(&f.pat, indexed.then_some(count as usize - 1))?;
                        if !matches!(pat, Pat::Wild(_)) {
                            let (name, mutable) = binding(pat)?;
                            if let Some(ty) = item_type {
                                self.frames
                                    .last_mut()
                                    .unwrap()
                                    .integer_types
                                    .insert(name.clone(), ty);
                            }
                            self.declare(
                                name,
                                Variable {
                                    value: Value::Array(row),
                                    mutable,
                                    fixed: false,
                                    shape: if chars && borrowed {
                                        Shape::RefCharItems
                                    } else if chars {
                                        Shape::Chars
                                    } else if borrowed {
                                        Shape::RefItems
                                    } else {
                                        Shape::Plain
                                    },
                                },
                                pat.span(),
                            )?;
                        }
                        self.block(&f.body, false)?;
                        self.leave_binding(s)?;
                    } else {
                        self.scoped(&f.body, None, false)?;
                    }
                    if self.end_iteration() {
                        break;
                    }
                }
            }
            // Advance in source order. No factorial-size intermediate allocation.
            let mut next = false;
            for pos in (0..k).rev() {
                let old = indices[pos];
                used[old] = false;
                if permutations {
                    if let Some(i) = ((old + 1)..n).find(|&i| !used[i]) {
                        indices[pos] = i;
                        used[i] = true;
                        let mut free = 0;
                        for slot in &mut indices[pos + 1..] {
                            while used[free] {
                                free += 1;
                            }
                            *slot = free;
                            used[free] = true;
                        }
                        next = true;
                        break;
                    }
                } else if old < n - k + pos {
                    for (j, slot) in indices[pos..].iter_mut().enumerate() {
                        *slot = old + 1 + j;
                    }
                    next = true;
                    break;
                }
            }
            if !next {
                break;
            }
        }
        Ok(count)
    }
}

struct Selection {
    values: Vec<i128>,
    range_inputs: Inputs,
    reads: Vec<Origin>,
    unique: bool,
    indexed: bool,
    chars: bool,
    borrowed: bool,
}
