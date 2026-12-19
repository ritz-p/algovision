use super::*;

impl Machine<'_> {
    pub(super) fn end_iteration(&mut self) -> bool {
        self.control.take() == Some(Control::Break) || self.returning.is_some()
    }
    pub(super) fn check_control(&self, s: Span) -> Result<()> {
        if self.control.is_some() {
            return Err(err(s, "ループの外で break / continue は使用できません"));
        }
        Ok(())
    }
    pub(super) fn variant_method(
        &mut self,
        m: &syn::ExprMethodCall,
        dest: Option<&mut Shape>,
        hint: Option<&str>,
    ) -> Result<Value> {
        let s = m.span();
        let op = m.method.to_string();
        if m.args.len() != usize::from(op == "unwrap_or" || op == "ok_or") {
            return Err(err(s, "引数が正しくありません"));
        }
        let inferred = self
            .number_type(&m.receiver)
            .or_else(|| {
                if op == "unwrap_or" {
                    self.number_type(m.args.first()?)
                } else {
                    None
                }
            })
            .map(scalars::IntType::name);
        let payload = match op.as_str() {
            "unwrap" | "unwrap_or" | "unwrap_or_default" | "ok" | "ok_or" => {
                hint.or(inferred.as_deref())
            }
            _ => None,
        };
        let (v, kind) = if matches!(op.as_str(), "unwrap_err" | "err") {
            let error = hint
                .and_then(scalars::IntType::named)
                .or_else(|| self.error_type(&m.receiver));
            let prev = std::mem::replace(&mut self.frames[self.base].expected_error, error);
            let result = self.eval_shaped_with_hint(&m.receiver, None);
            self.frames[self.base].expected_error = prev;
            result?
        } else {
            self.eval_shaped_with_hint(&m.receiver, payload)?
        };
        if let (Shape::RefTupleOption(width), "unwrap_or") = (&kind, op.as_str()) {
            let arg = &m.args[0];
            let (fallback, ty) = self.initializer(composite::inner(arg))?;
            if !(ty == Shape::RefTuple(*width)
                || matches!(arg, Expr::Reference(_)) && ty == Shape::Tuple(*width))
            {
                return Err(err(s, "既定値には同じ長さのタプル参照が必要です"));
            }
            if let Some(out) = dest {
                *out = Shape::RefTuple(*width);
            }
            return Ok(if let Value::SomeTuple(row) = v {
                Value::Array(row)
            } else {
                fallback
            });
        }
        if op == "unwrap_or" && kind.borrowed_option() && matches!(v, Value::Optional(_)) {
            let fallback = self.eval_with_hint(composite::inner(&m.args[0]), payload)?;
            let Value::Optional(x) = v else {
                unreachable!()
            };
            let value = match (kind, fallback) {
                (Shape::RefCharOption, Value::Character(c)) => {
                    eval::character(x.unwrap_or(c as i128), s)?
                }
                (Shape::RefBoolOption, Value::Bool(b)) => Value::Bool(x.map_or(b, |x| x != 0)),
                (Shape::RefOption, Value::Int(n)) => Value::Int(x.unwrap_or(n)),
                (Shape::RefOption | Shape::RefVacant(_), v) if x.is_none() => v,
                _ => return Err(err(s, "Option の要素型が異なります")),
            };
            if let Some(out) = dest {
                *out = Shape::Reference
            }
            return Ok(value);
        }
        if op == "unwrap_or_default" && matches!(v, Value::Optional(None)) {
            if let Shape::Vacant(default) = kind {
                if let Some(out) = dest {
                    *out = composite::item_kind(&default);
                }
                return Ok(*default);
            }
        }
        // Composite containers return the same None value as integer options.
        // Keep the shape of an explicit fallback, including borrowed lookups.
        if op == "unwrap_or"
            && matches!(v, Value::Optional(None))
            && matches!(kind, Shape::Composite | Shape::Vacant(_) | Shape::RefOption)
        {
            let borrowed = kind == Shape::RefOption;
            let arg = if borrowed {
                composite::inner(&m.args[0])
            } else {
                &m.args[0]
            };
            let (fallback, layout) = self.initializer_with_hint(arg, payload)?;
            if let Some(out) = dest {
                *out = if borrowed { Shape::Reference } else { layout };
            }
            return Ok(fallback);
        }
        if let Value::Composite(c) = &v {
            if c.form == Form::Some {
                return match op.as_str() {
                    "is_none" => Ok(Value::Bool(false)),
                    "is_some" => Ok(Value::Bool(true)),
                    "unwrap" | "unwrap_or_default" | "unwrap_or" => {
                        let value = c.items[0].clone();
                        if op == "unwrap_or" {
                            let arg = if kind == Shape::RefOption {
                                composite::inner(&m.args[0])
                            } else {
                                &m.args[0]
                            };
                            let fallback = self.typed_value(arg)?;
                            if !composite::same_kind(&value, &fallback) {
                                return Err(err(s, "Option の要素型が異なります"));
                            }
                        }
                        if let Some(out) = dest {
                            *out = if kind == Shape::RefOption {
                                Shape::Reference
                            } else {
                                composite::item_kind(&value)
                            };
                        }
                        Ok(value)
                    }
                    _ => Err(err(s, "Option の操作を確認してください")),
                };
            }
        }
        if let (
            Shape::CharOption | Shape::RefCharOption | Shape::BoolOption | Shape::RefBoolOption,
            Value::Optional(x),
        ) = (&kind, &v)
        {
            if matches!(op.as_str(), "unwrap" | "unwrap_or" | "unwrap_or_default") {
                if let Some(out) = dest {
                    if kind.borrowed_option() {
                        *out = Shape::Reference;
                    }
                }
                let fallback = match op.as_str() {
                    "unwrap_or" => Some(self.eval(&m.args[0])?),
                    "unwrap_or_default" if kind.char_option() => {
                        Some(Value::Character(char::default()))
                    }
                    "unwrap_or_default" => Some(Value::Bool(false)),
                    _ => None,
                };
                if fallback.as_ref().is_some_and(|v| {
                    !(kind.char_option() && matches!(v, Value::Character(_))
                        || kind.bool_option() && matches!(v, Value::Bool(_)))
                }) {
                    return Err(err(s, "Option の要素型が異なります"));
                }
                return match x {
                    Some(x) if kind.char_option() => eval::character(*x, s),
                    Some(x) => Ok(Value::Bool(*x != 0)),
                    None => fallback.ok_or_else(|| err(s, "取り出す値がありません")),
                };
            }
        }
        if op == "unwrap" {
            if let Some(dest) = dest {
                match kind {
                    Shape::RefOption => *dest = Shape::Reference,
                    Shape::RefTupleOption(w) => *dest = Shape::RefTuple(w),
                    _ => (),
                }
            }
        }
        if let (Value::Optional(None), Shape::TupleOption(width)) = (&v, kind) {
            if op == "unwrap_or_default" {
                return Ok(Value::Array(vec![0; width]));
            }
            if op == "unwrap_or" {
                let (fallback, kind) = self.initializer(&m.args[0])?;
                if kind != Shape::Tuple(width) {
                    return Err(err(s, "既定値のタプル型が一致しません"));
                }
                return Ok(fallback);
            }
        }
        let value = match (v, op.as_str()) {
            (Value::SomeTuple(row), "unwrap_or") => {
                let (_, kind) = self.initializer(&m.args[0])?;
                if kind != Shape::Tuple(row.len()) {
                    return Err(err(s, "既定値のタプル型が一致しません"));
                }
                return Ok(Value::Array(row));
            }
            (Value::Optional(None), "unwrap_or") => {
                let (default, kind) = self.initializer_with_hint(&m.args[0], payload)?;
                if matches!(default, Value::Int(_)) || matches!(kind, Shape::Tuple(_)) {
                    return Ok(default);
                }
                return Err(err(s, "整数またはタプルが必要です"));
            }
            (Value::SomeTuple(row), "unwrap" | "unwrap_or_default") => {
                return Ok(Value::Array(row))
            }
            (Value::SomeTuple(_), "is_some") => return Ok(Value::Bool(true)),
            (Value::SomeTuple(_), "is_none") => return Ok(Value::Bool(false)),
            (Value::Optional(x), "ok_or") => {
                let hint = self.frames[self.base]
                    .expected_error
                    .map(scalars::IntType::name);
                let arg = &m.args[0];
                let error = eval::int(self.eval_with_hint(arg, hint.as_deref())?, arg.span())?;
                return Ok(Value::Outcome(x.ok_or(error)));
            }
            (Value::Outcome(x), "ok") => return Ok(Value::Optional(x.ok())),
            (Value::Outcome(x), "err") => return Ok(Value::Optional(x.err())),
            (Value::Outcome(x), "unwrap_err") => {
                return x
                    .err()
                    .map(Value::Int)
                    .ok_or_else(|| err(s, "Ok を unwrap_err できません"))
            }
            (Value::Optional(x), "unwrap_or_default") => {
                return Ok(Value::Int(x.unwrap_or_default()))
            }
            (Value::Outcome(x), "unwrap_or_default") => {
                return Ok(Value::Int(x.unwrap_or_default()))
            }
            (Value::Optional(x), "is_some") => return Ok(Value::Bool(x.is_some())),
            (Value::Optional(x), "is_none") => return Ok(Value::Bool(x.is_none())),
            (Value::Outcome(x), "is_ok") => return Ok(Value::Bool(x.is_ok())),
            (Value::Outcome(x), "is_err") => return Ok(Value::Bool(x.is_err())),
            (Value::Optional(x), "unwrap" | "unwrap_or") => x,
            (Value::Outcome(x), "unwrap" | "unwrap_or") => x.ok(),
            _ => return Err(err(s, "Option / Result のメソッドを確認してください")),
        };
        if let Some(arg) = m.args.first() {
            let default = eval::int(self.eval_with_hint(arg, payload)?, arg.span())?;
            return Ok(Value::Int(value.unwrap_or(default)));
        }
        value
            .map(Value::Int)
            .ok_or_else(|| err(s, "None / Err を unwrap できません"))
    }

    // Test the whole payload before creating any bindings. A literal in a
    // tuple can disqualify the arm even after earlier fields have matched.
    fn payload_matches<'p>(
        &mut self,
        pat: &'p Pat,
        value: &Value,
        borrowed: bool,
        bindings: &mut Vec<(&'p Pat, Value, bool)>,
    ) -> Result<bool> {
        match (pat, value) {
            (Pat::Wild(_), _) => Ok(true),
            (Pat::Ident(_), _) => {
                bindings.push((pat, value.clone(), borrowed));
                Ok(true)
            }
            (Pat::Reference(r), v) => self.payload_matches(&r.pat, v, false, bindings),
            (Pat::Tuple(t), Value::Composite(c))
                if c.form == Form::Tuple && c.items.len() == t.elems.len() =>
            {
                for (p, v) in t.elems.iter().zip(&c.items) {
                    if !self.payload_matches(p, v, borrowed, bindings)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (_, Value::Int(n)) => self.integer_pattern(pat, *n),
            (_, Value::Character(ch)) => self.scalar_pattern(pat, *ch as i128, true),
            (Pat::Lit(l), v) => Ok(self.eval(&Expr::Lit(l.clone()))? == *v),
            _ => Err(err(pat.span(), "未対応の Option パターンです")),
        }
    }

    fn integer_pattern(&mut self, pat: &Pat, value: i128) -> Result<bool> {
        self.scalar_pattern(pat, value, false)
    }
    fn scalar_pattern(&mut self, pat: &Pat, value: i128, chars: bool) -> Result<bool> {
        match pat {
            Pat::Lit(l) => Ok(self.scalar_code(&Expr::Lit(l.clone()), chars)? == value),
            Pat::Or(o) => {
                let mut matched = false;
                for p in &o.cases {
                    matched |= self.scalar_pattern(p, value, chars)?;
                }
                Ok(matched)
            }
            Pat::Range(r) => {
                if let Some(lo) = &r.start {
                    if value < self.scalar_code(lo, chars)? {
                        return Ok(false);
                    }
                }
                if let Some(hi) = &r.end {
                    let bound = self.scalar_code(hi, chars)?;
                    return Ok(if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                        value <= bound
                    } else {
                        value < bound
                    });
                }
                Ok(true)
            }
            _ => Err(err(pat.span(), "整数、文字または範囲が必要です")),
        }
    }
    fn entry_field_matches(&mut self, p: &Pat, x: i128) -> Result<bool> {
        match p {
            Pat::Wild(_) | Pat::Ident(_) => Ok(true),
            Pat::Reference(r) => self.entry_field_matches(&r.pat, x),
            _ => self.integer_pattern(p, x),
        }
    }
    // None denotes a value context. Statement arms inherit the function's tail position.
    pub(super) fn choose(
        &mut self,
        m: &syn::ExprMatch,
        tail: Option<bool>,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let tuple = matches!(&*m.expr, Expr::Tuple(_))
            || matches!(&*m.expr,Expr::Index(i) if ident(&i.expr).is_ok_and(|name|self.variable(&name,m.span()).is_ok_and(|v|v.shape==Shape::Tuples||v.shape.tuple_width().is_some())))
            || ident(&m.expr).is_ok_and(|name| {
                self.variable(&name, m.span())
                    .is_ok_and(|v| matches!(v.shape, Shape::Tuple(_) | Shape::RefTuple(_)))
            });
        let entry = self.mutable_entry(&m.expr)?;
        let (subject, subject_kind) = if let Some(item) = &entry {
            (item.value.clone(), Shape::Plain)
        } else if tuple {
            self.initializer(&m.expr)?
        } else {
            self.eval_shaped(&m.expr)?
        };
        let payload_type = if matches!(subject, Value::Outcome(Err(_))) {
            self.error_type(&m.expr)
        } else {
            self.number_type(&m.expr)
        };
        for arm in &m.arms {
            let s = arm.pat.span();
            let mut bind = Vec::new();
            let mut entry_bind = None;
            let mut tuple_bind = None;
            let mut ref_binding = false;
            let mut copied_fields = Vec::new();
            let mut composite_bind = vec![];
            let result = match (&arm.pat, &subject) {
                (Pat::Wild(_), _) => true,
                (Pat::TupleStruct(t), Value::SomeTuple(_) | Value::Optional(Some(_)))
                    if entry.is_some() && t.path.is_ident("Some") && t.elems.len() == 1 =>
                {
                    let p = &t.elems[0];
                    entry_bind = Some(p);
                    match (&subject, p) {
                        (_, Pat::Wild(_)) => true,
                        (Value::Optional(Some(x)), _) => self.entry_field_matches(p, *x)?,
                        (Value::SomeTuple(row), Pat::Tuple(parts)) if parts.elems.len() == 2 => {
                            self.entry_field_matches(&parts.elems[0], row[0])?
                                && self.entry_field_matches(&parts.elems[1], row[1])?
                        }
                        _ => return Err(err(s, "マップの要素とパターンが一致しません")),
                    }
                }
                (Pat::Ident(id), Value::Composite(c))
                    if id.ident == "None" && c.form == Form::Some =>
                {
                    false
                }
                (Pat::TupleStruct(t), Value::Composite(c))
                    if t.path.is_ident("Some") && t.elems.len() == 1 && c.form == Form::Some =>
                {
                    self.payload_matches(
                        &t.elems[0],
                        &c.items[0],
                        subject_kind == Shape::RefOption,
                        &mut composite_bind,
                    )?
                }
                (Pat::Tuple(t), Value::Array(items)) if tuple && t.elems.len() == items.len() => {
                    ref_binding = matches!(subject_kind, Shape::RefTuple(_));
                    let mut yes = true;
                    for (p, &x) in t.elems.iter().zip(items) {
                        match p {
                            Pat::Wild(_) => (),
                            Pat::Ident(_) => bind.push((binding(p)?, x)),
                            _ => yes &= self.integer_pattern(p, x)?,
                        }
                    }
                    yes
                }
                (p @ Pat::Ident(_), Value::Int(x)) => {
                    bind.push((binding(p)?, *x));
                    true
                }
                (p @ (Pat::Range(_) | Pat::Or(_)), Value::Int(x)) => self.integer_pattern(p, *x)?,
                (p @ Pat::Ident(_), Value::Character(ch)) => {
                    bind.push((binding(p)?, *ch as i128));
                    true
                }
                (p @ (Pat::Lit(_) | Pat::Range(_) | Pat::Or(_)), Value::Character(ch)) => {
                    self.scalar_pattern(p, *ch as i128, true)?
                }
                (p @ Pat::Ident(_), v @ Value::Text(_)) => {
                    self.payload_matches(p, v, false, &mut composite_bind)?
                }
                (Pat::Or(o), Value::Text(t)) => {
                    let mut found = false;
                    for p in &o.cases {
                        let Pat::Lit(l) = p else {
                            return Err(err(p.span(), "文字列リテラルが必要です"));
                        };
                        let syn::Lit::Str(v) = &l.lit else {
                            return Err(err(p.span(), "文字列が必要です"));
                        };
                        found |= v.value() == *t;
                    }
                    found
                }
                (Pat::Lit(l), _) => self.eval(&Expr::Lit(l.clone()))? == subject,
                (Pat::Ident(id), Value::SomeTuple(_)) if id.ident == "None" => false,
                (Pat::TupleStruct(t), Value::SomeTuple(row))
                    if t.path.is_ident("Some") && t.elems.len() == 1 =>
                {
                    let mut pat = &t.elems[0];
                    ref_binding = matches!(subject_kind, Shape::RefTupleOption(_))
                        && !matches!(pat, Pat::Reference(_));
                    if let Pat::Reference(r) = pat {
                        pat = &r.pat;
                    }
                    match pat {
                        Pat::Wild(_) => true,
                        Pat::Ident(_) => {
                            tuple_bind = Some((binding(pat)?, row));
                            true
                        }
                        Pat::Tuple(parts) if parts.elems.len() == row.len() => {
                            let mut yes = true;
                            for (p, &x) in parts.elems.iter().zip(row) {
                                match p {
                                    Pat::Wild(_) => (),
                                    Pat::Ident(_) => bind.push((binding(p)?, x)),
                                    Pat::Reference(r) if ref_binding => {
                                        if !matches!(*r.pat, Pat::Wild(_)) {
                                            let b = binding(&r.pat)?;
                                            copied_fields.push(b.0.clone());
                                            bind.push((b, x));
                                        }
                                    }
                                    _ => yes &= self.integer_pattern(p, x)?,
                                }
                            }
                            yes
                        }
                        _ => return Err(err(s, "タプルのフィールド数が一致しません")),
                    }
                }
                (Pat::Ident(id), Value::Optional(x)) if id.ident == "None" => x.is_none(),
                (Pat::TupleStruct(t), _) if t.elems.len() == 1 => {
                    let value = match &subject {
                        Value::Optional(x) if t.path.is_ident("Some") => *x,
                        Value::Outcome(x) if t.path.is_ident("Ok") => x.ok(),
                        Value::Outcome(x) if t.path.is_ident("Err") => x.err(),
                        _ => return Err(err(s, "値とパターンの型が異なります")),
                    };
                    match (value, &t.elems[0]) {
                        (None, _) => false,
                        (Some(_), Pat::Wild(_)) => true,
                        (Some(x), Pat::Reference(r))
                            if subject_kind.char_option()
                                && subject_kind.borrowed_option()
                                && matches!(&*r.pat, Pat::Lit(_) | Pat::Range(_) | Pat::Or(_)) =>
                        {
                            self.scalar_pattern(&r.pat, x, true)?
                        }
                        (Some(x), Pat::Reference(r)) if subject_kind.borrowed_option() => {
                            if !matches!(*r.pat, Pat::Wild(_)) {
                                bind.push((binding(&r.pat)?, x));
                            }
                            true
                        }
                        (Some(x), p @ Pat::Ident(_)) => {
                            ref_binding = subject_kind.borrowed_option();
                            bind.push((binding(p)?, x));
                            true
                        }
                        (Some(x), p) => self.scalar_pattern(p, x, subject_kind.char_option())?,
                    }
                }
                _ => return Err(err(s, "未対応の match パターンです")),
            };
            self.emit(s, Action::ConditionEvaluated { result })?;
            if !result {
                continue;
            }
            let mut selected = self.events.len();
            let outer = self.guard.replace(selected);
            self.sequence += 1;
            let id = self.sequence;
            self.frames.push(Frame {
                id,
                ..Default::default()
            });
            if let (Some(entry), Some(pat)) = (&entry, entry_bind) {
                self.bind_entry(entry, pat, false)?;
            }
            let bound = entry_bind.is_some()
                || !bind.is_empty()
                || tuple_bind.is_some()
                || !composite_bind.is_empty();
            for (pat, value, borrowed) in composite_bind {
                self.bind_composite(pat, value, borrowed, false)?;
            }
            if let Some(((name, mutable), row)) = tuple_bind {
                self.declare(
                    name,
                    Variable {
                        mutable,
                        shape: if ref_binding {
                            Shape::RefTuple(row.len())
                        } else {
                            Shape::Tuple(row.len())
                        },
                        value: Value::Array(row.clone()),
                        fixed: false,
                    },
                    s,
                )?;
            }
            for ((name, mutable), x) in bind {
                let ref_binding = ref_binding && !copied_fields.contains(&name);
                if let Some(ty) = payload_type {
                    if matches!(
                        subject,
                        Value::Int(_) | Value::Optional(Some(_)) | Value::Outcome(_)
                    ) {
                        self.frames
                            .last_mut()
                            .unwrap()
                            .integer_types
                            .insert(name.clone(), ty);
                    }
                }
                self.declare(
                    name,
                    Variable {
                        value: if subject_kind.bool_option() {
                            Value::Bool(x != 0)
                        } else if subject_kind.char_option()
                            || matches!(subject, Value::Character(_))
                        {
                            eval::character(x, s)?
                        } else {
                            Value::Int(x)
                        },
                        mutable,
                        fixed: false,
                        shape: if matches!(subject, Value::Character(_)) {
                            subject_kind.clone()
                        } else if ref_binding {
                            Shape::Reference
                        } else {
                            Shape::Plain
                        },
                    },
                    s,
                )?;
            }
            if let Some((_, condition)) = &arm.guard {
                if !self.condition(condition)? {
                    if bound {
                        self.leave_binding(s)?;
                    } else {
                        self.frames.pop();
                    }
                    self.guard = outer;
                    continue;
                }
                selected = self.events.len();
                self.guard = Some(selected);
            }
            let value = if let Some(tail) = tail {
                self.statement(&arm.body, tail)?;
                None
            } else {
                let expr = if let Expr::Block(b) = &*arm.body {
                    let [syn::Stmt::Expr(expr, None)] = b.block.stmts.as_slice() else {
                        return Err(err(s, "値を返す分岐には単一の式を指定してください"));
                    };
                    expr
                } else {
                    &arm.body
                };
                let value = self.branch_value(expr, hint, shape)?;
                self.retain_branch_type(m.span(), expr);
                // The consumer is emitted after the enclosing guard is restored.
                // Keep the arm decision on the result, including individual cells.
                let decision = Origin {
                    step: selected,
                    ..Default::default()
                };
                self.add_origin(decision);
                if matches!(value, Value::Array(_) | Value::Matrix { .. }) {
                    for cell in &mut self.pending.cells {
                        flow::add_input(cell, &mut self.pending.partial, decision);
                    }
                }
                Some(value)
            };
            self.frames.pop();
            if bound {
                self.emit(arm.body.span(), Action::ScopeExited)?;
                if let Some(event) = self.events.last_mut() {
                    event.scope = id
                }
            }
            if self.returning.is_none() {
                self.guard = outer
            }
            return Ok(value);
        }
        Err(err(m.span(), "一致する match の分岐がありません"))
    }
}
