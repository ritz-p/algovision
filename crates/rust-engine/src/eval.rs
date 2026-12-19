use super::*;
use algovision_trace::Access;
use syn::{parse::Parser, punctuated::Punctuated, BinOp as B, Lit, Token};

pub fn args(m: &syn::Macro) -> Result<Vec<Expr>> {
    Ok(Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(m.tokens.clone())
        .map_err(syntax)?
        .into_iter()
        .collect())
}
pub fn int(v: Value, s: Span) -> Result<i128> {
    if let Value::Int(i) = v {
        Ok(i)
    } else {
        Err(err(s, "整数が必要です"))
    }
}
pub(super) fn character(value: i128, s: Span) -> Result<Value> {
    u32::try_from(value)
        .ok()
        .and_then(char::from_u32)
        .map(Value::Character)
        .ok_or_else(|| err(s, "文字コードが不正です"))
}
pub(super) fn vec_element(path: &syn::Path) -> Option<&syn::Type> {
    let segment = path.segments.iter().find(|seg| seg.ident == "Vec")?;
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first() {
        Some(syn::GenericArgument::Type(t)) if args.args.len() == 1 => Some(t),
        _ => None,
    }
}
pub(super) fn explicit_char_vec(path: &syn::Path) -> bool {
    matches!(vec_element(path), Some(syn::Type::Path(t)) if t.path.is_ident("char"))
}
pub(super) fn char_vec_type(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Infer(_) => true,
        syn::Type::Path(p) => {
            explicit_char_vec(&p.path) || matches!(vec_element(&p.path), Some(syn::Type::Infer(_)))
        }
        _ => false,
    }
}
fn boolean(v: Value, s: Span) -> Result<bool> {
    if let Value::Bool(i) = v {
        Ok(i)
    } else {
        Err(err(s, "bool が必要です"))
    }
}
pub fn math(op: &B, a: i128, b: i128, s: Span) -> Result<i128> {
    let x = match op {
        B::Add(_) | B::AddAssign(_) => a.checked_add(b),
        B::Sub(_) | B::SubAssign(_) => a.checked_sub(b),
        B::Mul(_) | B::MulAssign(_) => a.checked_mul(b),
        B::Div(_) | B::DivAssign(_) => a.checked_div(b),
        B::Rem(_) | B::RemAssign(_) => a.checked_rem(b),
        B::BitAnd(_) | B::BitAndAssign(_) => Some(a & b),
        B::BitOr(_) | B::BitOrAssign(_) => Some(a | b),
        B::BitXor(_) | B::BitXorAssign(_) => Some(a ^ b),
        B::Shl(_) | B::ShlAssign(_) if (0..64).contains(&b) => Some(a << b),
        B::Shr(_) | B::ShrAssign(_) if (0..64).contains(&b) => Some(a >> b),
        B::Shr(_) | B::ShrAssign(_) | B::Shl(_) | B::ShlAssign(_) => {
            return Err(err(s, "シフト数は 0 ～ 63 で指定してください"))
        }
        _ => return Err(err(s, "未対応の演算子です")),
    };
    x.filter(|i| (MIN_INT..=MAX_INT).contains(i))
        .ok_or_else(|| err(s, "ゼロ除算または整数の範囲超過です"))
}
impl Machine<'_> {
    pub fn integer(&mut self, e: &Expr) -> Result<i128> {
        int(self.eval(e)?, e.span())
    }
    pub(super) fn scalar_code(&mut self, expr: &Expr, chars: bool) -> Result<i128> {
        if !chars {
            return self.integer(expr);
        }
        match self.eval(expr)? {
            Value::Character(ch) => Ok(ch as i128),
            _ => Err(err(expr.span(), "文字が必要です")),
        }
    }
    pub fn index(&mut self, e: &Expr) -> Result<usize> {
        usize::try_from(self.integer(e)?).map_err(|_| err(e.span(), "負の添字は使用できません"))
    }
    pub fn condition(&mut self, e: &Expr) -> Result<bool> {
        self.pending = flow::expression(e);
        let result = boolean(self.eval(e)?, e.span())?;
        self.emit(e.span(), Action::ConditionEvaluated { result })?;
        self.pending = Inputs::default();
        Ok(result)
    }
    fn operand(
        &mut self,
        e: &Expr,
        comparison: bool,
        hint: Option<&str>,
    ) -> Result<(Value, Shape, Option<Access>)> {
        let mut e = e;
        {
            while let Expr::Reference(r) = e {
                if r.mutability.is_some() {
                    break;
                }
                e = &r.expr;
            }
        }
        let (value, kind) = self.eval_shaped_with_hint(e, hint)?;
        // Tuple literals and collection entries must compare in the same representation.
        let v = if (comparison && !matches!(kind, Shape::OrderedSet(_))) || kind == Shape::Set {
            composite::normalize_item(value, &kind)
        } else {
            value
        };
        let at = match self.events.last().map(|ev| &ev.action) {
            Some(Action::ArrayRead { name, index, .. }) if matches!(e, Expr::Index(_)) => {
                Some(Access {
                    name: name.clone(),
                    index: *index,
                    label: if let Expr::Index(i) = e {
                        i.index.span().source_text().filter(|t| t.len() <= 18)
                    } else {
                        None
                    },
                })
            }
            _ => None,
        };
        Ok((v, kind, at))
    }
    fn binary(
        &mut self,
        b: &syn::ExprBinary,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Value> {
        let s = b.span();
        let comparison = matches!(
            b.op,
            B::Gt(_) | B::Lt(_) | B::Ge(_) | B::Le(_) | B::Eq(_) | B::Ne(_)
        );
        let outer = comparison.then(|| std::mem::take(&mut self.pending));
        let shift = matches!(b.op, B::Shl(_) | B::Shr(_));
        let inferred = self
            .number_type(&b.left)
            .or_else(|| {
                if shift {
                    None
                } else {
                    self.number_type(&b.right)
                }
            })
            .map(scalars::IntType::name);
        let expected = inferred
            .as_deref()
            .or_else(|| hint.filter(|h| !comparison && scalars::IntType::named(h).is_some()));
        let (lhs, lhs_shape, left) = self.operand(&b.left, comparison, expected)?;
        // Fenwick's low bit is independent of the width of the unsigned type.
        // Do not approximate wrapping_neg() for arbitrary expressions.
        if let (B::BitAnd(_), Expr::Path(p), Expr::MethodCall(m)) = (&b.op, &*b.left, &*b.right) {
            if m.method == "wrapping_neg"
                && m.args.is_empty()
                && matches!(&*m.receiver, Expr::Path(q) if p.path.get_ident().is_some_and(|id|q.path.is_ident(id)))
            {
                let x = int(lhs, s)?;
                return Ok(Value::Int(x.isolate_lowest_one()));
            }
        }
        match b.op {
            B::And(_) => {
                return Ok(Value::Bool(
                    boolean(lhs, s)? && boolean(self.eval(&b.right)?, s)?,
                ))
            }
            B::Or(_) => {
                return Ok(Value::Bool(
                    boolean(lhs, s)? || boolean(self.eval(&b.right)?, s)?,
                ))
            }
            _ => (),
        }
        let (rhs, rhs_shape, right) =
            self.operand(&b.right, comparison, if shift { None } else { expected })?;
        if let (Value::Float(a), Value::Float(c)) = (&lhs, &rhs) {
            if !comparison {
                return numeric::float_math(&b.op, *a, *c, s);
            }
        }
        let empty_outer = |v: &Value, shape: &Shape| match (v, shape) {
            (Value::Array(_), Shape::Segments(_, offsets)) => offsets.len() == 1,
            (Value::Array(data), Shape::Plain) | (Value::Matrix { data, .. }, _) => data.is_empty(),
            _ => false,
        };
        let (a, c) = match (&lhs, &rhs) {
            (Value::Matrix { .. } | Value::Array(_), Value::Matrix { .. } | Value::Array(_))
                if matches!(b.op, B::Eq(_) | B::Ne(_))
                    && (empty_outer(&lhs, &lhs_shape) || empty_outer(&rhs, &rhs_shape)) =>
            {
                (
                    i128::from(empty_outer(&lhs, &lhs_shape) != empty_outer(&rhs, &rhs_shape)),
                    0,
                )
            }
            (Value::Matrix { data: a, .. }, Value::Matrix { data: other, .. })
                if matches!(b.op, B::Eq(_) | B::Ne(_))
                    && matches!(lhs_shape, Shape::Cube(..))
                    && matches!(rhs_shape, Shape::Cube(..)) =>
            {
                // A plane's flattened width alone cannot distinguish 1x2 from 2x1.
                (i128::from(a != other || lhs_shape != rhs_shape), 0)
            }
            (Value::Matrix { .. }, Value::Matrix { .. })
            | (Value::Matrix { .. }, Value::Array(_))
            | (Value::Array(_), Value::Matrix { .. })
                if matches!(b.op, B::Eq(_) | B::Ne(_)) =>
            {
                let a = Self::nested_item(lhs.clone(), lhs_shape.clone(), s)?;
                let b = Self::nested_item(rhs.clone(), rhs_shape.clone(), s)?;
                (i128::from(a != b), 0)
            }
            (Value::Array(_), Value::Array(_))
                if matches!(lhs_shape, Shape::Segments(..))
                    && matches!(rhs_shape, Shape::Segments(..))
                    && matches!(b.op, B::Eq(_) | B::Ne(_)) =>
            {
                (i128::from(lhs_shape != rhs_shape || lhs != rhs), 0)
            }
            (Value::Array(a), Value::Array(c)) if comparison => (a.cmp(c) as i128, 0),
            (Value::Float(a), Value::Float(c)) if comparison => (
                a.partial_cmp(c).ok_or_else(|| err(s, "比較できません"))? as i128,
                0,
            ),
            (Value::Composite(c), Value::Array(a)) | (Value::Array(a), Value::Composite(c))
                if matches!(b.op, B::Eq(_) | B::Ne(_)) && c.form == Form::Vector =>
            {
                let kind = if matches!(lhs, Value::Array(_)) {
                    &lhs_shape
                } else {
                    &rhs_shape
                };
                let equal = if *kind == Shape::Plain && a.is_empty() {
                    c.items.is_empty()
                } else {
                    let cells = composite::vector_cells(c, kind)
                        .ok_or_else(|| err(s, "配列の要素型が一致しません"))?;
                    &cells == a
                };
                (i128::from(!equal), 0)
            }
            (Value::Composite(a), Value::Composite(c)) if matches!(b.op, B::Eq(_) | B::Ne(_)) => {
                (i128::from(a != c), 0)
            }
            (Value::Composite(a), Value::Composite(c))
                if comparison
                    && a.form == Form::Tuple
                    && c.form == Form::Tuple
                    && a.items.len() == c.items.len() =>
            {
                let mut order = std::cmp::Ordering::Equal;
                for (x, y) in a.items.iter().zip(&c.items) {
                    let (Value::Int(x), Value::Int(y)) = (x, y) else {
                        return Err(err(s, "順序比較には整数タプルが必要です"));
                    };
                    order = order.then(x.cmp(y));
                }
                (order as i128, 0)
            }
            (Value::Composite(c), Value::Optional(n))
            | (Value::Optional(n), Value::Composite(c))
                if c.form == Form::Some && matches!(b.op, B::Eq(_) | B::Ne(_)) =>
            {
                let equal = matches!((c.items.as_slice(),n),([Value::Int(x)],Some(y)) if x==y);
                (i128::from(!equal), 0)
            }
            (Value::Optional(a), Value::Optional(c)) if comparison => (a.cmp(c) as i128, 0),
            (Value::Character(a), Value::Character(c)) if comparison => (*a as i128, *c as i128),
            (Value::Text(a), Value::Text(c)) if comparison => (a.cmp(c) as i128, 0),
            (Value::Int(a), Value::Int(c)) => (*a, *c),
            (Value::Bool(a), Value::Bool(c)) if matches!(b.op, B::Eq(_) | B::Ne(_)) => {
                (*a as i128, *c as i128)
            }
            _ => return Err(err(s, "演算できない型の組み合わせです")),
        };
        let (op, result) = match b.op {
            B::Gt(_) => (">", a > c),
            B::Lt(_) => ("<", a < c),
            B::Ge(_) => (">=", a >= c),
            B::Le(_) => ("<=", a <= c),
            B::Eq(_) => ("==", a == c),
            B::Ne(_) => ("!=", a != c),
            _ => {
                let result = if lhs_shape == Shape::Mint || rhs_shape == Shape::Mint {
                    if let Some(dest) = shape {
                        *dest = Shape::Mint
                    }
                    contest_libs::calculate(&b.op, a, c, s)?
                } else {
                    math(&b.op, a, c, s)?
                };
                if self.pending.operator.is_some() {
                    self.pending.operands = Some([a, c]);
                }
                return Ok(Value::Int(result));
            }
        };
        self.emit(
            s,
            Action::Comparison {
                left,
                right,
                lhs,
                rhs,
                op: op.into(),
                result,
            },
        )?;
        if let Some(outer) = outer {
            let inputs = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&inputs);
        }
        Ok(Value::Bool(result))
    }
    pub fn eval(&mut self, e: &Expr) -> Result<Value> {
        self.eval_with_hint(e, None)
    }
    pub(super) fn eval_with_hint(&mut self, e: &Expr, hint: Option<&str>) -> Result<Value> {
        self.eval_into(e, hint, None)
    }
    // Bindings and debug output need the shape of the actual result. Carry it
    // through transparent wrappers without evaluating range bounds twice.
    pub(super) fn eval_shaped(&mut self, e: &Expr) -> Result<(Value, Shape)> {
        self.eval_shaped_with_hint(e, None)
    }
    pub(super) fn eval_shaped_with_hint(
        &mut self,
        e: &Expr,
        hint: Option<&str>,
    ) -> Result<(Value, Shape)> {
        let mut shape = Shape::Plain;
        let value = self.eval_into(e, hint, Some(&mut shape))?;
        if let Value::SomeTuple(row) = &value {
            if !matches!(shape, Shape::RefTupleOption(_)) {
                shape = Shape::TupleOption(row.len());
            }
        }
        Ok((value, shape))
    }
    pub(super) fn branch_value(
        &mut self,
        tail: &Expr,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Value> {
        // Keep the same constructor semantics as a direct let binding.
        // In scalar contexts (e.g. input parsing), retain the type hint.
        let v = if let Some(dest) = shape {
            let (value, selected_shape) = self.initializer_with_hint(tail, hint)?;
            *dest = selected_shape;
            value
        } else {
            self.eval_with_hint(tail, hint)?
        };
        // Resolve the selected binding while its local writers are still in scope.
        if matches!(v, Value::Array(_) | Value::Matrix { .. }) {
            if let Some(path) = flow::binding_source(tail) {
                self.capture_row(&ident(path)?);
            }
        }
        Ok(v)
    }
    fn if_value(
        &mut self,
        branch: &syn::ExprIf,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Value> {
        let Some((_, otherwise)) = &branch.else_branch else {
            return Err(err(branch.span(), "値を返す if 式には else が必要です"));
        };
        let outer = std::mem::take(&mut self.pending);
        let take = self.condition(&branch.cond)?;
        let selected = self.events.len();
        let guard = self.guard.replace(selected);
        let block = if take {
            Some(&branch.then_branch)
        } else if let Expr::Block(b) = &**otherwise {
            Some(&b.block)
        } else {
            None
        };
        let value = if let Some(b) = block {
            let Some((syn::Stmt::Expr(tail, None), prefix)) = b.stmts.split_last() else {
                return Err(err(b.span(), "if 式の分岐の末尾に値を指定してください"));
            };
            if !prefix.is_empty() {
                self.sequence += 1;
                self.frames.push(Frame {
                    id: self.sequence,
                    ..Default::default()
                });
                self.statements(prefix, false)?;
                if self.control.is_some() || self.returning.is_some() {
                    return Err(err(b.span(), "if 式の途中で制御を移す操作は未対応です"));
                }
            }
            self.pending = Inputs::default();
            self.emit(tail.span(), Action::LineExecuted)?;
            self.pending = flow::expression(tail);
            let v = self.branch_value(tail, hint, shape)?;
            self.retain_branch_type(branch.span(), tail);
            if !prefix.is_empty() {
                self.leave_binding(b.brace_token.span.close())?;
            }
            v
        } else {
            let v = self.eval_into(otherwise, hint, shape)?;
            self.retain_branch_type(branch.span(), otherwise);
            v
        };
        self.guard = guard;
        // Keep dependencies from earlier operands and only the evaluated arm.
        let inner = std::mem::replace(&mut self.pending, outer);
        self.merge_inputs(&inner);
        let decision = Origin {
            step: selected,
            ..Default::default()
        };
        self.add_origin(decision);
        if matches!(value, Value::Array(_) | Value::Matrix { .. }) {
            self.pending.cells = inner.cells;
            for cell in &mut self.pending.cells {
                flow::add_input(cell, &mut self.pending.partial, decision);
            }
        }
        Ok(value)
    }
    pub(super) fn eval_into(
        &mut self,
        e: &Expr,
        hint: Option<&str>,
        mut shape: Option<&mut Shape>,
    ) -> Result<Value> {
        if let Expr::Block(b) = e {
            let Some((syn::Stmt::Expr(tail, None), prefix)) = b.block.stmts.split_last() else {
                return Err(err(e.span(), "ブロックの末尾に値が必要です"));
            };
            let outer = std::mem::take(&mut self.pending);
            self.sequence += 1;
            self.frames.push(Frame {
                id: self.sequence,
                ..Default::default()
            });
            self.statements(prefix, false)?;
            if self.control.is_some() || self.returning.is_some() {
                return Err(err(e.span(), "ブロック式内の制御移動は未対応です"));
            }
            self.pending = flow::expression(tail);
            let v = self.branch_value(tail, hint, shape)?;
            self.retain_branch_type(e.span(), tail);
            self.leave_binding(b.block.brace_token.span.close())?;
            let inputs = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&inputs);
            if matches!(v, Value::Array(_) | Value::Matrix { .. }) {
                self.pending.cells = inputs.cells;
            }
            return Ok(v);
        }
        if let Expr::Call(c) = e {
            if let Some(v) = self.radix_call(c, shape.as_deref_mut())? {
                return Ok(v);
            }
        }
        // A declared method on a record takes precedence over imported built-ins.
        if let Expr::MethodCall(m) = e {
            if let Some(call) = self.record_call(m) {
                return self.call_value(&call, shape);
            }
        }
        if let Some((v, kind)) = self.contest_value(e)? {
            if let Some(dest) = shape {
                *dest = kind
            }
            return Ok(v);
        }
        if let Expr::MethodCall(m) = e {
            if m.method == "peek" || m.method == "pop" {
                let kind = ident(&m.receiver).ok().and_then(|n| {
                    let v = self.variable(&n, m.span()).ok()?;
                    match (&v.shape, m.method == "peek") {
                        (Shape::MinScalar, false) => Some(Shape::Plain),
                        (Shape::MinPairs | Shape::FirstReverse, true) => {
                            Some(Shape::RefTupleOption(2))
                        }
                        (
                            Shape::MinScalar | Shape::MinChars | Shape::MinRefChars | Shape::Heap,
                            true,
                        ) => Some(Shape::RefOption),
                        _ => None,
                    }
                });
                if let Some(kind) = kind {
                    if let Some(out) = shape {
                        *out = kind;
                    }
                    return self
                        .container_method(m, false)?
                        .ok_or_else(|| err(m.span(), "値がありません"));
                }
            }
            if let Some(v) = self.case_method(m, hint, shape.as_deref_mut())? {
                return Ok(v);
            }
            if let Some(v) = self.projected_map(m, shape.as_deref_mut())? {
                return Ok(v);
            }
            if let Some(v) = self.range_step(m, shape.as_deref_mut())? {
                return Ok(v);
            }
            if let Some(v) = self.row_operation(m, shape.as_deref_mut())? {
                return Ok(v);
            }
            if let Some(v) = self.adapters(m, hint, shape.as_deref_mut())? {
                return Ok(v);
            }

            if m.method == "split_off" && m.args.len() == 1 {
                let name = ident(&m.receiver)?;
                let at = self.index(&m.args[0])?;
                let var = self.writable(&name, m.span())?;
                let (part, kind) = match (&mut var.value, &var.shape) {
                    (Value::Text(t), Shape::Plain | Shape::Reference) if t.is_char_boundary(at) => {
                        (Value::Text(t.split_off(at)), Shape::Plain)
                    }
                    (
                        Value::Array(a),
                        kind @ (Shape::Chars | Shape::Plain | Shape::Bools | Shape::Reference),
                    ) if !var.fixed && at <= a.len() => (
                        Value::Array(a.split_off(at)),
                        if *kind == Shape::Reference {
                            Shape::Plain
                        } else {
                            kind.clone()
                        },
                    ),
                    _ => {
                        return Err(err(
                            m.span(),
                            "split_off の範囲・UTF-8 の文字境界と型を確認してください",
                        ))
                    }
                };
                let value = var.value.clone();
                self.note(&name, None);
                self.capture_row(&name);
                let mut tail = self.pending.clone();
                if !self.pending.cells.is_empty() && matches!(part, Value::Array(_)) {
                    tail.cells = self.pending.cells.split_off(at);
                }
                self.emit(
                    m.span(),
                    Action::VariableChanged {
                        name: name.clone(),
                        value,
                    },
                )?;
                self.pending = tail;
                if let Some(dest) = shape {
                    *dest = kind
                }
                return Ok(part);
            }
            if m.method == "contains"
                && m.args.len() == 1
                && (ident(&m.receiver).is_ok_and(|n| {
                    self.variable(&n, m.span())
                        .is_ok_and(|v| matches!(v.value, Value::Text(_)))
                }) || matches!(
                    &*m.receiver,
                    Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(_),
                        ..
                    })
                ))
            {
                let text = self.text_value(&m.receiver)?;
                let arg = self.eval(composite::inner(&m.args[0]))?;
                return Ok(Value::Bool(match arg {
                    Value::Character(c) => text.contains(c),
                    Value::Text(t) => text.contains(&t),
                    _ => return Err(err(m.span(), "文字または文字列が必要です")),
                }));
            }

            if (m.method == "copied" || m.method == "cloned")
                && m.args.is_empty()
                && (matches!(&*m.receiver,Expr::MethodCall(c) if self.is_sequence_get(c) || c.method=="first" || c.method=="last" || c.method=="front" || c.method=="back" || c.method=="peek")
                    || ident(&m.receiver).is_ok_and(|n| {
                        self.variable(&n, m.span()).is_ok_and(|v| {
                            v.shape.borrowed_option() || matches!(v.shape, Shape::RefTupleOption(_))
                        })
                    }))
            {
                let (v, k) = self.eval_shaped(&m.receiver)?;
                let owned = match k {
                    Shape::RefCharOption => Shape::CharOption,
                    Shape::RefBoolOption => Shape::BoolOption,
                    Shape::RefTupleOption(n) => Shape::TupleOption(n),
                    Shape::RefVacant(default) => Shape::Vacant(default),
                    Shape::RefOption => composite::item_kind(&v),
                    _ => return Err(err(m.span(), "参照を持つ Option が必要です")),
                };
                if let Some(out) = shape {
                    *out = owned;
                }
                return Ok(v);
            }
            if let Some(value) = self.sequence_lookup(m, shape.as_deref_mut())? {
                return Ok(value);
            }
            if let Some(value) = self.window_method(m)? {
                return Ok(value);
            }
            if let Some(value) = self.composite_method(m)? {
                // Owned map options use the same scalar representation
                // as Some(n) and None. A lookup instead carries a borrowed payload.
                if m.method == "remove" || m.method == "insert" {
                    if let Value::Composite(c) = &value {
                        match (c.form, c.items.as_slice()) {
                            (Form::Some, [Value::Int(n)]) => return Ok(Value::Optional(Some(*n))),
                            (Form::Some, [Value::Character(ch)]) => {
                                if let Some(out) = shape {
                                    *out = Shape::CharOption;
                                }
                                return Ok(Value::Optional(Some(*ch as i128)));
                            }
                            _ => (),
                        }
                    }
                }
                if matches!(&*m.receiver, Expr::Index(_))
                    && matches!(m.method.to_string().as_str(), "get" | "insert" | "remove")
                {
                    if let Some(out) = shape {
                        *out = if m.method == "get" {
                            Shape::RefOption
                        } else {
                            composite::item_kind(&value)
                        }
                    }
                    return Ok(value);
                }
                if let Some(out) = shape {
                    *out = match m.method.to_string().as_str() {
                        "get" | "last" | "first" | "front" | "back" => {
                            let name = ident(&m.receiver)?;
                            let var = self.variable(&name, m.span())?;
                            if matches!(value, Value::Optional(None))
                                && matches!(&var.value,Value::Composite(c) if matches!(c.form,Form::Vector|Form::Queue))
                            {
                                match composite::vacant_shape(&var.value, &var.shape) {
                                    Shape::Vacant(v) => Shape::RefVacant(v),
                                    _ => Shape::RefOption,
                                }
                            } else {
                                Shape::RefOption
                            }
                        }
                        "clone" if matches!(&*m.receiver, Expr::Path(_)) => {
                            match &self.variable(&ident(&m.receiver)?, m.span())?.shape {
                                kind @ (Shape::RefOption
                                | Shape::NestedOrdered(_)
                                | Shape::Vacant(_)) => kind.clone(),
                                _ => composite::item_kind(&value),
                            }
                        }
                        "remove" | "insert" | "pop" | "pop_front" | "pop_back"
                            if matches!(value, Value::Optional(None)) =>
                        {
                            let var = self.variable(&ident(&m.receiver)?, m.span())?;
                            composite::missing_option(var)
                        }
                        _ if matches!(value, Value::Optional(None)) => Shape::Composite,
                        _ => composite::item_kind(&value),
                    };
                }
                return Ok(value);
            }
            if let Some(value) = self.scalar_method(m, hint, shape.as_deref_mut())? {
                return Ok(value);
            }
            if let Some(value) = self.range_method(m, hint, shape.as_deref_mut())? {
                return Ok(value);
            }
            if let Some(value) = self.character_method(m, hint, shape.as_deref_mut())? {
                return Ok(value);
            }
            match m.method.to_string().as_str() {
                "pop"
                    if m.args.is_empty()
                        && ident(&m.receiver).is_ok_and(|n| {
                            self.variable(&n, m.span()).is_ok_and(|v| {
                                matches!(
                                    v.shape,
                                    Shape::Plain
                                        | Shape::Reference
                                        | Shape::Chars
                                        | Shape::Bools
                                        | Shape::Tuples
                                        | Shape::Pairs
                                        | Shape::TupleVec(_)
                                )
                            })
                        }) =>
                {
                    let n = ident(&m.receiver)?;
                    let result = self
                        .vec_pop(n.clone(), false, m.span())?
                        .unwrap_or(Value::Optional(None));
                    if let Some(out) = shape {
                        match self.variable(&n, m.span())?.shape {
                            Shape::Chars => *out = Shape::CharOption,
                            Shape::Bools => *out = Shape::BoolOption,
                            Shape::TupleVec(w) => *out = Shape::TupleOption(w),
                            _ => (),
                        }
                    }
                    return Ok(result);
                }
                "pop_first" | "pop_last"
                    if m.args.is_empty()
                        && ident(&m.receiver).is_ok_and(|n| {
                            self.variable(&n, m.span())
                                .is_ok_and(|v| v.shape == Shape::OrderedMap)
                        }) =>
                {
                    if let Some(out) = shape {
                        *out = Shape::TupleOption(2);
                    }
                    return self
                        .container_method(m, false)?
                        .ok_or_else(|| err(m.span(), "キーと値が必要です"));
                }
                "len" | "is_empty"
                    if m.args.is_empty()
                        && (matches!(&*m.receiver, Expr::Call(_))
                            || matches!(&*m.receiver,Expr::MethodCall(inner) if matches!(inner.method.to_string().as_str(),"unwrap"|"unwrap_or"|"unwrap_or_default"))) =>
                {
                    let (value, layout) = self.initializer(&m.receiver)?;
                    let length = match value {
                        Value::Text(t) => t.len(),
                        Value::Matrix { data, cols } => data.len() / cols.max(1),
                        Value::Composite(c) if c.form != Form::Tuple => {
                            c.items.len() / if c.form == Form::Map { 2 } else { 1 }
                        }
                        Value::Array(_) if matches!(layout, Shape::Segments(..)) => {
                            let Shape::Segments(_, offsets) = layout else {
                                unreachable!()
                            };
                            offsets.len() - 1
                        }
                        Value::Array(data) => {
                            data.len()
                                / match layout {
                                    Shape::Map | Shape::RefKeyMap | Shape::OrderedMap => 2,
                                    Shape::OrderedSet(w) => w.max(1),
                                    Shape::Tuple(_) | Shape::Record(_) => {
                                        return Err(err(m.span(), "コレクションが必要です"))
                                    }
                                    _ => layout.tuple_width().unwrap_or(1),
                                }
                        }
                        _ => return Err(err(m.span(), "コレクションが必要です")),
                    };
                    return Ok(if m.method == "len" {
                        Value::Int(length as i128)
                    } else {
                        Value::Bool(length == 0)
                    });
                }
                "get" | "pop_first" | "pop_last"
                    if ident(&m.receiver).is_ok_and(|n| {
                        self.variable(&n, m.span())
                            .is_ok_and(|v| matches!(v.shape, Shape::OrderedSet(_)))
                    }) =>
                {
                    let name = ident(&m.receiver)?;
                    let result = self
                        .container_method(m, false)?
                        .ok_or_else(|| err(m.span(), "集合の要素が必要です"))?;
                    if let (Some(out), Shape::OrderedSet(w)) =
                        (shape, &self.variable(&name, m.span())?.shape)
                    {
                        if *w > 1 {
                            *out = if m.method == "get" {
                                Shape::RefTupleOption(*w)
                            } else {
                                Shape::TupleOption(*w)
                            }
                        } else if m.method == "get" {
                            *out = Shape::RefOption
                        }
                    }
                    return Ok(result);
                }
                "or_insert" | "or_default" => {
                    let (name, index) = self.entry_slot(m)?;
                    if self.is_composite(&name, m.span()) {
                        return self.composite_read(&name, index, m.span());
                    }
                    return self.iter_read(&name, index, m.span()).map(Value::Int);
                }
                "binary_search"
                | "binary_search_by"
                | "binary_search_by_key"
                | "partition_point" => return self.search(m),
                "count" if m.args.is_empty() => {
                    if let Expr::MethodCall(inner) = &*m.receiver {
                        if matches!(
                            inner.method.to_string().as_str(),
                            "permutations" | "combinations"
                        ) {
                            return self.enumerate_rows(inner, None).map(Value::Int);
                        }
                    }
                }
                "first" | "last" | "first_key_value" | "last_key_value" | "next" | "next_back"
                    if m.args.is_empty() =>
                {
                    if let Some(items) = self.ordered_items(&m.receiver)? {
                        let row = if matches!(
                            m.method.to_string().as_str(),
                            "last" | "next_back" | "last_key_value"
                        ) {
                            items.rows.last()
                        } else {
                            items.rows.first()
                        };
                        if items.width == 1
                            && (items.borrowed || matches!(&*m.receiver, Expr::Path(_)))
                        {
                            if let Some(dest) = shape.as_deref_mut() {
                                *dest = Shape::RefOption;
                            }
                        }
                        if items.width > 1 {
                            if let Some(dest) = shape.as_deref_mut() {
                                *dest = if matches!(
                                    self.variable(&items.name, m.span())?.shape,
                                    Shape::OrderedSet(_)
                                        | Shape::OrderedMap
                                        | Shape::Map
                                        | Shape::RefKeyMap
                                ) && (items.borrowed
                                    || matches!(&*m.receiver, Expr::Path(_)))
                                {
                                    Shape::RefTupleOption(items.width)
                                } else {
                                    Shape::TupleOption(items.width)
                                };
                            }
                        }
                        let row = row
                            .map(|r| self.read_ordered_row(&items.name, r.clone(), m.span()))
                            .transpose()?;
                        return Ok(match row {
                            None => Value::Optional(None),
                            Some(a) if a.len() == 1 => Value::Optional(Some(a[0])),
                            Some(a) => Value::SomeTuple(a),
                        });
                    }
                }
                _ => (),
            }
            if matches!(
                m.method.to_string().as_str(),
                "sqrt"
                    | "round"
                    | "ceil"
                    | "floor"
                    | "sin"
                    | "cos"
                    | "tan"
                    | "powi"
                    | "powf"
                    | "hypot"
            ) {
                return self.float_method(m);
            }
            if let Some(value) = self.io_value(m, hint)? {
                return Ok(value);
            }
        }
        let s = e.span();
        // A sibling expression can determine the width before we know which
        // branch will run. Inspect the AST without evaluating the other arm.
        let inferred =
            if hint.is_none() && matches!(e, Expr::If(_) | Expr::Match(_) | Expr::Array(_)) {
                self.number_type(e).map(scalars::IntType::name)
            } else {
                None
            };
        let hint = hint.or(inferred.as_deref());
        match e {
            Expr::If(branch) => self.if_value(branch, hint, shape),
            Expr::Path(p) if self.constant(&p.path).is_some() => {
                Ok(self.constant(&p.path).unwrap())
            }
            Expr::Path(p) if numeric::constant(&p.path).is_some() => {
                Ok(Value::Int(numeric::constant(&p.path).unwrap()))
            }
            Expr::Cast(c) if matches!(&*c.ty,syn::Type::Path(p) if p.path.is_ident("f64")) => {
                match self.eval(&c.expr)? {
                    Value::Int(x) => numeric::float(x as f64, s),
                    v @ Value::Float(_) => Ok(v),
                    _ => Err(err(s, "数値が必要です")),
                }
            }
            Expr::Cast(c) => {
                if !calls::integer_type(&c.ty) {
                    return Err(err(s, "as の変換先には整数型を指定してください"));
                }
                let v = match self.eval(&c.expr)? {
                    Value::Bool(flag) => return Ok(Value::Int(i128::from(flag))),
                    Value::Character(c) => c as i128,
                    Value::Int(v) => v,
                    Value::Float(f) => return numeric::cast_float(f, &c.ty, s),
                    _ => return Err(err(s, "整数または bool が必要です")),
                };
                let syn::Type::Path(path) = &*c.ty else {
                    unreachable!()
                };
                let n = match path.path.get_ident().unwrap().to_string().as_str() {
                    "i128" => v,
                    "u128" if v >= 0 => v,
                    "u128" => return Err(err(s, "整数の範囲超過です")),
                    "i8" => i128::from(v as i8),
                    "i16" => i128::from(v as i16),
                    "i32" => i128::from(v as i32),
                    "i64" | "isize" => i128::from(v as i64),
                    "u8" => i128::from(v as u8),
                    "u16" => i128::from(v as u16),
                    "u32" => i128::from(v as u32),
                    "u64" | "usize" => i128::from(v as u64),
                    _ => unreachable!(),
                };
                if !(MIN_INT..=MAX_INT).contains(&n) {
                    return Err(err(s, "整数の範囲超過です"));
                }
                Ok(Value::Int(n))
            }
            Expr::Lit(l) => match &l.lit {
                Lit::Float(f) => numeric::float(f.base10_parse().map_err(syntax)?, s),
                Lit::Int(i) if i.suffix() == "f64" => {
                    numeric::float(i.base10_parse().map_err(syntax)?, s)
                }
                Lit::Int(i) => i
                    .base10_parse::<i128>()
                    .ok()
                    .filter(|v| *v <= MAX_INT)
                    .map(Value::Int)
                    .ok_or_else(|| err(s, "整数の範囲超過です")),
                Lit::Byte(b) => Ok(Value::Int(i128::from(b.value()))),
                Lit::Char(c) => Ok(Value::Character(c.value())),
                Lit::Str(t) => Ok(Value::Text(t.value())),
                Lit::Bool(b) => Ok(Value::Bool(b.value)),
                _ => Err(err(s, "未対応のリテラルです")),
            },
            Expr::Reference(r)
                if r.mutability.is_none()
                    && matches!(&*r.expr,Expr::Index(row) if !matches!(&*row.index, Expr::Range(_)) && self.segment_name(&row.expr).is_some()) =>
            {
                self.eval_into(&r.expr, hint, shape)
            }
            Expr::Reference(r)
                if r.mutability.is_none()
                    && matches!(&*r.expr,Expr::Index(i) if matches!(&*i.index,Expr::Range(_))) =>
            {
                let value = self.eval_into(&r.expr, None, shape.as_deref_mut())?;
                if let Some(dest @ Shape::Chars) = shape {
                    *dest = Shape::SharedChars;
                }
                Ok(value)
            }
            Expr::Index(i) if matches!(&*i.index, Expr::Range(_)) => {
                let Expr::Range(r) = &*i.index else {
                    unreachable!()
                };
                self.slice_value(i, r, shape)
            }
            Expr::Call(c) if matches!(&*c.func,Expr::Path(p) if p.path.segments.len()==2&&p.path.segments[0].ident=="String") =>
            {
                let Expr::Path(p) = &*c.func else {
                    unreachable!()
                };
                match (p.path.segments[1].ident.to_string().as_str(), c.args.len()) {
                    ("new", 0) => Ok(Value::Text(String::new())),
                    ("from", 1) => match self.eval(&c.args[0])? {
                        v @ Value::Text(_) => Ok(v),
                        _ => Err(err(s, "文字列が必要です")),
                    },
                    _ => Err(err(s, "未対応の String 操作です")),
                }
            }
            Expr::MethodCall(m) if m.method == "abs" && m.args.is_empty() => {
                match self.eval_with_hint(&m.receiver, hint)? {
                    Value::Float(f) => numeric::float(f.abs(), s),
                    v => Ok(Value::Int(int(v, s)?.abs())),
                }
            }
            Expr::MethodCall(m)
                if (m.method == "abs_diff" || m.method == "pow") && m.args.len() == 1 =>
            {
                let (a, b) = if m.method == "pow" {
                    let (operand, kind) = self.eval_shaped_with_hint(&m.receiver, hint)?;
                    let a = int(operand, s)?;
                    if kind == Shape::Mint {
                        let exp = int(self.eval_with_hint(&m.args[0], Some("u64"))?, s)?;
                        if exp < 0 {
                            return Err(err(s, "指数は非負整数です"));
                        }
                        if let Some(out) = shape {
                            *out = Shape::Mint
                        }
                        return Ok(Value::Int(contest_libs::power(a, exp)));
                    }
                    (a, int(self.eval_with_hint(&m.args[0], Some("u32"))?, s)?)
                } else {
                    let ty = self
                        .number_type(&m.receiver)
                        .or_else(|| self.number_type(&m.args[0]))
                        .map(scalars::IntType::name);
                    (
                        int(self.eval_with_hint(&m.receiver, ty.as_deref())?, s)?,
                        int(self.eval_with_hint(&m.args[0], ty.as_deref())?, s)?,
                    )
                };
                let value = if m.method == "pow" {
                    a.checked_pow(
                        u32::try_from(b)
                            .map_err(|_| err(s, "指数は u32 の範囲で指定してください"))?,
                    )
                } else {
                    Some((a - b).abs())
                };
                value
                    .filter(|v| (MIN_INT..=MAX_INT).contains(v))
                    .map(Value::Int)
                    .ok_or_else(|| err(s, "整数の範囲超過です"))
            }
            Expr::MethodCall(m)
                if (m.method == "min" || m.method == "max") && m.args.len() == 1 =>
            {
                let inferred = self.number_type(e).map(scalars::IntType::name);
                let width = hint.or(inferred.as_deref());
                let (receiver, receiver_shape) = self.eval_shaped_with_hint(&m.receiver, width)?;
                let left = int(receiver, m.receiver.span())?;
                let first = self.events.len();
                let arg = if let Expr::Reference(r) = &m.args[0] {
                    &*r.expr
                } else {
                    &m.args[0]
                };
                let right = int(self.eval_with_hint(arg, width)?, arg.span())?;
                if receiver_shape == Shape::Reference {
                    if let Some(out) = shape {
                        *out = Shape::Reference
                    }
                }
                let last = self.events.len();
                let take_left = if m.method == "min" {
                    left <= right
                } else {
                    left > right
                };
                if first > 0
                    && first < last
                    && matches!(&*m.receiver, Expr::Index(_))
                    && matches!(m.args[0], Expr::Index(_))
                {
                    self.pending.choice = Some([first, last, if take_left { first } else { last }]);
                }
                Ok(Value::Int(if take_left { left } else { right }))
            }
            Expr::MethodCall(m) if m.method == "join" && m.args.len() == 1 => {
                let Expr::MethodCall(iter) = &*m.receiver else {
                    return Err(err(s, "配列.iter().join(区切り文字) を使用してください"));
                };
                if iter.method != "iter" || !iter.args.is_empty() {
                    return Err(err(s, "join は iter() に対応しています"));
                }
                if let Expr::Index(i) = &*iter.receiver {
                    if ident(&i.expr).is_ok_and(|n| self.is_composite(&n, s)) {
                        let v = self.eval(&iter.receiver)?;
                        let Value::Composite(c) = v else {
                            return Err(err(s, "集合が必要です"));
                        };
                        if c.form != Form::OrderedSet {
                            return Err(err(s, "BTreeSet が必要です"));
                        }
                        let separator = self.text_value(&m.args[0])?;
                        let mut text = String::new();
                        for (j, x) in c.items.into_iter().enumerate() {
                            if j > 0 {
                                text.push_str(&separator)
                            }
                            text.push_str(&int(x, s)?.to_string());
                            if text.len() > MAX_STDIN {
                                return Err(err(s, "連結結果が長すぎます"));
                            }
                        }
                        return Ok(Value::Text(text));
                    }
                }
                if let Some((name, row)) = self.row_iterator(&m.receiver)? {
                    let Value::Array(data) = self.read_segment(&name, row, s)? else {
                        return Err(err(s, "一次元の行が必要です"));
                    };
                    let separator = self.text_value(&m.args[0])?;
                    let row_kind = self.row_kind(&name, s)?;
                    let mut text = String::new();
                    for (i, value) in data.into_iter().enumerate() {
                        if i > 0 {
                            text.push_str(&separator);
                        }
                        match row_kind {
                            Shape::Chars => text.push_str(&segments::text(&[value])),
                            Shape::Bools => {
                                text.push_str(if value == 0 { "false" } else { "true" })
                            }
                            _ => text.push_str(&value.to_string()),
                        }
                        if text.len() > MAX_STDIN {
                            return Err(err(s, "連結結果が長すぎます"));
                        }
                    }
                    return Ok(Value::Text(text));
                }
                let name = ident(&iter.receiver)?;
                let separator = self.text_value(&m.args[0])?;
                let chars = match self.variable(&name, s)?.shape {
                    Shape::Chars | Shape::RefCharItems => true,
                    Shape::Plain | Shape::RefItems | Shape::Reference => false,
                    _ => return Err(err(s, "一次元の整数配列か文字配列が必要です")),
                };
                let mut text = String::new();
                for i in 0..self.array(&name, s)?.len() {
                    if i > 0 {
                        text.push_str(&separator)
                    }
                    let v = self.array(&name, s)?[i];
                    if chars {
                        text.push(char::from_u32(v as u32).ok_or_else(|| err(s, "不正な文字です"))?)
                    } else {
                        text.push_str(&v.to_string());
                    }
                    if text.len()
                        > if self.profile.is_some() {
                            1024 * 1024
                        } else {
                            32768
                        }
                    {
                        return Err(err(s, "連結結果が長すぎます"));
                    }
                    self.note(&name, Some(i));
                }
                Ok(Value::Text(text))
            }
            Expr::MethodCall(m) if m.method == "trim" && m.args.is_empty() => {
                Ok(Value::Text(self.text_value(&m.receiver)?.trim().to_owned()))
            }
            Expr::MethodCall(m)
                if matches!(
                    m.method.to_string().as_str(),
                    "map" | "map_err" | "and_then" | "any" | "all" | "find"
                ) =>
            {
                self.transform(m, shape, hint)
            }
            Expr::MethodCall(m) if m.args.is_empty() && m.method == "clone" => {
                let name = ident(clone_source(&m.receiver))?;
                let source = self.variable(&name, s)?;
                let can_clone = match source.shape {
                    // Vec fields are passed to methods by reference. A slice
                    // is fixed and must not become an owned Vec via clone().
                    Shape::Reference => !source.fixed && matches!(source.value, Value::Array(_)),
                    Shape::RefOption
                    | Shape::RefVacant(_)
                    | Shape::Composite
                    | Shape::Vacant(_) => {
                        matches!(source.value, Value::Optional(None))
                    }
                    Shape::Plain
                    | Shape::Chars
                    | Shape::RefCharItems
                    | Shape::RefItems
                    | Shape::RefTupleItems(_)
                    | Shape::Pairs
                    | Shape::Tuples
                    | Shape::Deque
                    | Shape::EmptyDeque
                    | Shape::Map
                    | Shape::RefKeyMap
                    | Shape::OrderedMap
                    | Shape::Set
                    | Shape::Heap
                    | Shape::MinPairs
                    | Shape::MinScalar
                    | Shape::FirstReverse
                    | Shape::MinChars
                    | Shape::MinRefChars
                    | Shape::Tuple(_)
                    | Shape::OrderedSet(_)
                    | Shape::TupleDeque(_)
                    | Shape::TupleVec(_)
                    | Shape::CharOption
                    | Shape::RefCharOption
                    | Shape::RefTupleOption(_)
                    | Shape::TupleOption(_)
                    | Shape::Bools
                    | Shape::Segments(..) => true,
                    _ => false,
                };
                if self.variable(&name, s)?.shape == Shape::Reference
                    && matches!(
                        self.variable(&name, s)?.value,
                        Value::Int(_) | Value::Character(_) | Value::Bool(_)
                    )
                {
                    return self.eval(&m.receiver);
                }
                if !can_clone {
                    return Err(err(s, "通常の変数のみ複製できます"));
                }
                let v = self.eval_into(&m.receiver, None, shape)?;
                if matches!(v, Value::Array(_) | Value::Matrix { .. }) {
                    self.capture_row(&name);
                }
                Ok(v)
            }
            Expr::MethodCall(m) if m.args.is_empty() && m.method == "to_string" => {
                match self.eval(&m.receiver)? {
                    v @ Value::Text(_) => Ok(v),
                    Value::Character(c) => Ok(Value::Text(c.to_string())),
                    Value::Int(i) => Ok(Value::Text(i.to_string())),
                    _ => Err(err(s, "文字か整数が必要です")),
                }
            }
            Expr::MethodCall(m) if m.args.is_empty() && m.method == "to_vec" => {
                let value = self.eval_into(&m.receiver, None, shape.as_deref_mut())?;
                if let Some(dest @ Shape::SharedChars) = shape {
                    *dest = Shape::Chars;
                }
                match value {
                    v @ Value::Array(_) => Ok(v),
                    _ => Err(err(s, "配列が必要です")),
                }
            }
            Expr::MethodCall(m)
                if m.method == "count"
                    && m.args.is_empty()
                    && matches!(&*m.receiver,Expr::MethodCall(c) if c.method=="chars") =>
            {
                let Expr::MethodCall(c) = &*m.receiver else {
                    unreachable!()
                };
                Ok(Value::Int(self.chars(c)?.chars().count() as i128))
            }
            Expr::MethodCall(m)
                if m.method == "collect"
                    || (m.args.is_empty()
                        && matches!(m.method.to_string().as_str(), "product" | "min" | "max"))
                    || m.method == "fold"
                    || m.method == "reduce"
                    || ((m.method == "sum" || m.method == "count")
                        && matches!(&*m.receiver,Expr::MethodCall(c) if matches!(c.method.to_string().as_str(),"map"|"filter"|"filter_map"|"take_while"|"skip_while"|"skip"|"take"|"flat_map"|"flatten")||matches!(c.method.to_string().as_str(),"copied"|"cloned")&&matches!(&*c.receiver,Expr::MethodCall(flat) if flat.method=="flatten"))) =>
            {
                self.pipeline(m, hint, shape)
            }
            Expr::Paren(p) => self.eval_into(&p.expr, hint, shape),
            Expr::Unary(u) => match u.op {
                syn::UnOp::Deref(_) => match &*u.expr {
                    Expr::Unary(v)
                        if matches!(v.op, syn::UnOp::Deref(_))
                            && self.variable(&ident(&v.expr)?, s)?.shape == Shape::DoubleRef =>
                    {
                        self.eval(&v.expr)
                    }
                    Expr::Path(_)
                        if self.variable(&ident(&u.expr)?, s)?.shape == Shape::DoubleRef =>
                    {
                        let value = self.eval(&u.expr)?;
                        if let Some(dest) = shape {
                            *dest = Shape::Reference;
                        }
                        Ok(value)
                    }
                    Expr::Path(_)
                        if matches!(
                            self.variable(&ident(&u.expr)?, s)?.shape,
                            Shape::RefTuple(_)
                        ) =>
                    {
                        let (v, Shape::RefTuple(w)) = self.eval_shaped(&u.expr)? else {
                            unreachable!()
                        };
                        if let Some(dest) = shape {
                            *dest = Shape::Tuple(w);
                        }
                        Ok(v)
                    }
                    Expr::Field(f)
                        if ident(&f.base).is_ok_and(|n| {
                            self.variable(&n, s)
                                .is_ok_and(|v| matches!(v.shape, Shape::RefTuple(_)))
                        }) =>
                    {
                        self.eval(&u.expr)
                    }
                    Expr::Index(i)
                        if self.variable(&ident(&i.expr)?, s)?.shape.borrowed_items() =>
                    {
                        self.eval(&u.expr)
                    }
                    Expr::Path(_)
                        if self.reference_param(&ident(&u.expr)?)
                            || self.variable(&ident(&u.expr)?, s)?.shape == Shape::Reference =>
                    {
                        let value = self.eval_into(&u.expr, None, shape.as_deref_mut())?;
                        if let Some(dest @ Shape::Reference) = shape {
                            *dest = composite::item_kind(&value);
                        }
                        Ok(value)
                    }

                    Expr::MethodCall(m)
                        if matches!(
                            m.method.to_string().as_str(),
                            "unwrap" | "or_insert" | "or_default" | "min" | "max"
                        ) =>
                    {
                        let (value, kind) = self.eval_shaped(&u.expr)?;
                        if let Some(out) = shape {
                            if kind != Shape::Reference {
                                *out = match kind {
                                    Shape::RefTuple(w) => Shape::Tuple(w),
                                    other => other,
                                };
                            }
                        }
                        Ok(value)
                    }
                    _ => Err(err(s, "参照引数が必要です")),
                },
                syn::UnOp::Neg(_) => match self.eval_shaped(&u.expr)? {
                    (Value::Int(n), Shape::Mint) => {
                        if let Some(out) = shape {
                            *out = Shape::Mint
                        }
                        Ok(Value::Int((-n).rem_euclid(contest_libs::MOD)))
                    }
                    (Value::Float(f), _) => numeric::float(-f, s),
                    (v, _) => math(&B::Sub(Default::default()), 0, int(v, s)?, s).map(Value::Int),
                },
                syn::UnOp::Not(_) => match self.eval_with_hint(&u.expr, hint)? {
                    Value::Int(n) => {
                        let kind = self
                            .number_type(&u.expr)
                            .or_else(|| hint.and_then(scalars::IntType::named));
                        let v = match kind {
                            Some(t) if t.limits().0 == 0 => t.mask(!n) as i128,
                            _ => !n,
                        };
                        if !(MIN_INT..=MAX_INT).contains(&v) {
                            return Err(err(s, "整数の範囲外です"));
                        }
                        Ok(Value::Int(v))
                    }
                    v => Ok(Value::Bool(!boolean(v, s)?)),
                },
                _ => Err(err(s, "未対応の単項演算です")),
            },
            Expr::Binary(b) => self.binary(b, hint, shape),
            Expr::Tuple(t) => {
                let (value, kind) = self.tuple_value(t)?;
                if let Some(out) = shape {
                    *out = kind;
                }
                Ok(value)
            }
            Expr::Match(m) => self
                .choose(m, None, hint, shape)?
                .ok_or_else(|| err(s, "値が必要です")),
            Expr::Path(p) if p.path.is_ident("None") => Ok(Value::Optional(None)),
            Expr::Call(c) if matches!(&*c.func,Expr::Path(p) if p.path.is_ident("Some")||p.path.is_ident("Ok")||p.path.is_ident("Err")) =>
            {
                if c.args.len() != 1 {
                    return Err(err(s, "整数の引数が必要です"));
                }
                let error = self.frames[self.base]
                    .expected_error
                    .map(scalars::IntType::name);
                let payload = if ident(&c.func)? == "Err" {
                    error.as_deref()
                } else {
                    hint.filter(|h| scalars::IntType::named(h).is_some())
                };
                let (value, kind) = self.initializer_with_hint(&c.args[0], payload)?;
                if ident(&c.func)? == "Some" {
                    if let Value::Character(ch) = value {
                        if let Some(out) = shape {
                            *out = Shape::character_payload(kind == Shape::Reference);
                        }
                        return Ok(Value::Optional(Some(ch as i128)));
                    }
                }
                if ident(&c.func)? == "Some" && matches!(kind, Shape::Tuple(_)) {
                    if let Value::Array(row) = value {
                        return Ok(Value::SomeTuple(row));
                    }
                }
                if ident(&c.func)? == "Some"
                    && matches!(
                        value,
                        Value::Bool(_) | Value::Text(_) | Value::Float(_) | Value::Composite(_)
                    )
                {
                    if let Some(out) = shape {
                        *out = Shape::Composite;
                    }
                    return Ok(composite::group(Form::Some, vec![value]));
                }
                let v = int(value, s)?;
                Ok(match ident(&c.func)?.as_str() {
                    "Some" => Value::Optional(Some(v)),
                    "Ok" => Value::Outcome(Ok(v)),
                    _ => Value::Outcome(Err(v)),
                })
            }
            Expr::MethodCall(m)
                if matches!(
                    m.method.to_string().as_str(),
                    "is_some"
                        | "is_none"
                        | "is_ok"
                        | "is_err"
                        | "unwrap_or"
                        | "unwrap"
                        | "unwrap_or_default"
                        | "ok_or"
                        | "ok"
                        | "err"
                        | "unwrap_err"
                ) && !(m.method == "unwrap"
                    && matches!(&*m.receiver, Expr::MethodCall(inner) if !self.is_sequence_get(inner) && !matches!(inner.method.to_string().as_str(),"checked_pow"|"copied"|"cloned"|"unwrap"|"unwrap_or"|"unwrap_or_default"|"clone"|"nth"|"to_digit"|"map"|"map_err"|"and_then"|"find"|"reduce"|"ok"|"ok_or"|"err"|"min"|"max"|"first"|"last"|"next"|"next_back"|"first_key_value"|"last_key_value"|"binary_search"|"binary_search_by"|"binary_search_by_key"))) =>
            {
                let value = self.variant_method(m, shape.as_deref_mut(), hint)?;
                if let (Value::Array(row), Some(out)) = (&value, shape) {
                    if !matches!(out, Shape::RefTuple(_)) {
                        *out = Shape::Tuple(row.len());
                    }
                }
                Ok(value)
            }
            Expr::Path(_) => {
                let name = ident(e)?;
                self.note(&name, None);
                let var = self.variable(&name, s)?;
                if let Some(dest) = shape {
                    if self.is_shared_slice(&name) {
                        *dest = Shape::SharedChars;
                    } else if !matches!(var.shape, Shape::Reference | Shape::DoubleRef)
                        || matches!(var.value, Value::Composite(_) | Value::Character(_))
                    {
                        *dest = var.shape.clone();
                    }
                }
                Ok(var.value.clone())
            }
            Expr::Array(a) => self.list_shaped(a.elems.iter(), s, shape, hint),
            Expr::Call(c)
                if c.args.is_empty()
                    && matches!(&*c.func,Expr::Path(p) if p.path.segments.len()==2 && p.path.segments[0].ident=="Vec" && p.path.segments[1].ident=="new") =>
            {
                if let (Some(out), Expr::Path(p)) = (shape, &*c.func) {
                    if explicit_char_vec(&p.path) {
                        *out = Shape::Chars;
                    }
                }
                Ok(Value::Array(vec![]))
            }
            Expr::Call(c) => self.call_value(c, shape),
            Expr::Macro(m) if m.mac.path.is_ident("format") => {
                self.format_text(&m.mac).map(Value::Text)
            }
            Expr::Macro(m) if m.mac.path.is_ident("vec") => {
                let mut group =
                    proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.mac.tokens.clone());
                group.set_span(s);
                let array = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(group).into())
                    .map_err(syntax)?;
                self.eval_into(&array, hint, shape)
            }
            Expr::Repeat(r) => self.repeat(r, shape, hint),
            Expr::Field(f) => {
                if let syn::Member::Unnamed(k) = &f.member {
                    let base = if let Expr::Index(row) = &*f.base {
                        &*row.expr
                    } else {
                        &*f.base
                    };
                    if ident(base).is_ok_and(|n| self.is_composite(&n, s)) {
                        let Value::Composite(c) = self.eval(&f.base)? else {
                            return Err(err(s, "タプルが必要です"));
                        };
                        return c
                            .items
                            .get(k.index as usize)
                            .cloned()
                            .ok_or_else(|| err(s, "タプルの範囲外です"));
                    }
                }
                if let Some(v) = self.tree_field(f)? {
                    return Ok(v);
                }
                if let syn::Member::Unnamed(field) = &f.member {
                    if matches!(&*f.base, Expr::Call(_) | Expr::MethodCall(_)) {
                        let index = field.index as usize;
                        return match self.eval_shaped(&f.base)? {
                            (Value::Array(pair), Shape::Tuple(_) | Shape::RefTuple(_)) => {
                                pair.get(index).copied().map(Value::Int)
                            }
                            (Value::Composite(c), _) if c.form == Form::Tuple => {
                                c.items.into_iter().nth(index)
                            }
                            _ => return Err(err(s, "タプルが必要です")),
                        }
                        .ok_or_else(|| err(s, "タプルのフィールドが範囲外です"));
                    }
                }
                if let Expr::Index(row) = &*f.base {
                    let ((name, index), address) =
                        self.address_inputs(|vm| vm.row_field(row, &f.member))?;
                    let (Value::Matrix { data, .. } | Value::Array(data)) =
                        &self.variable(&name, s)?.value
                    else {
                        unreachable!()
                    };
                    let value = data[index];
                    self.emit_with_address(
                        s,
                        Action::ArrayRead { name, index, value },
                        Some(address),
                    )?;
                    return Ok(Value::Int(value));
                }
                let (name, index) = self.field(f)?;
                let value = self.array(&name, s)?[index];
                self.emit(s, Action::ArrayRead { name, index, value })?;
                Ok(Value::Int(value))
            }
            Expr::Index(i) => {
                if matches!(&*i.expr, Expr::Field(_))
                    || matches!(&*i.expr,Expr::Index(row) if ident(&row.expr).is_ok_and(|n|self.is_composite(&n,s)))
                {
                    let row = self.eval(&i.expr)?;
                    if let Value::Composite(c) = &row {
                        if c.form == Form::Map {
                            let key = self.typed_value(composite::inner(&i.index))?;
                            return c
                                .items
                                .as_chunks::<2>()
                                .0
                                .iter()
                                .find(|p| p[0] == key)
                                .map(|p| p[1].clone())
                                .ok_or_else(|| err(s, "キーが見つかりません"));
                        }
                    }
                    let index = self.index(&i.index)?;
                    return match row {
                        Value::Array(a) => a.get(index).copied().map(Value::Int),
                        Value::Composite(c) if c.form == Form::Vector => {
                            c.items.get(index).cloned()
                        }
                        _ => None,
                    }
                    .ok_or_else(|| err(s, "コレクションの添字が不正です"));
                }
                if let Ok(name) = ident(&i.expr) {
                    if self.is_composite(&name, s) {
                        let index = self.composite_index(&name, &i.index, s)?;
                        let v = self.composite_read(&name, index, s)?;
                        if let Some(out) = shape {
                            *out = composite::item_kind(&v);
                        }
                        return Ok(v);
                    }
                    if let Some(width) = self.variable(&name, s)?.shape.tuple_width() {
                        let row = self.index(&i.index)?;
                        if let Some(dest) = shape {
                            *dest = if self.variable(&name, s)?.shape.borrowed_items() {
                                Shape::RefTuple(width)
                            } else {
                                Shape::Tuple(width)
                            };
                        }
                        return Ok(Value::Array(self.sequence_tuple(&name, row, s)?));
                    }
                }
                if let Some(name) = self.segment_name(&i.expr) {
                    let r = self.index(&i.index)?;
                    if let Some(out) = shape {
                        *out = self.row_kind(&name, s)?;
                    }
                    return self.read_segment(&name, r, s);
                }
                let ((name, index), address) = self.address_inputs(|vm| vm.cell(i))?;
                let data = match &self.variable(&name, s)?.value {
                    Value::Array(data) | Value::Matrix { data, .. } => data,
                    _ => return Err(err(s, "配列が必要です")),
                };
                let value = *data
                    .get(index)
                    .ok_or_else(|| err(s, format!("添字 {index} は配列の範囲外です")))?;
                if self.variable(&name, s)?.shape.borrowed_items() {
                    if let Some(dest) = shape {
                        *dest = Shape::Reference;
                    }
                }
                let is_bool = self.row_kind(&name, s)? == Shape::Bools;
                let is_char = matches!(
                    self.variable(&name, s)?.shape,
                    Shape::Chars | Shape::RefCharItems | Shape::Segments(RowKind::Chars, _)
                );
                self.emit_with_address(s, Action::ArrayRead { name, index, value }, Some(address))?;
                if is_bool {
                    return Ok(Value::Bool(value != 0));
                }
                if is_char {
                    return character(value, s);
                }
                Ok(Value::Int(value))
            }
            Expr::MethodCall(m)
                if (m.method == "sum" || m.method == "count") && m.args.is_empty() =>
            {
                self.reduce(m)
            }
            Expr::MethodCall(m)
                if matches!(
                    m.method.to_string().as_str(),
                    "pop_front" | "pop_back" | "front" | "back"
                ) && m.args.is_empty() =>
            {
                let n = ident(&m.receiver)?;
                if !self.variable(&n, s)?.shape.is_deque() {
                    return Err(err(s, "VecDeque が必要です"));
                }
                if self.array(&n, s)?.is_empty() {
                    self.container_method(m, false)?;
                    if let (Some(dest), Some(width)) =
                        (shape, self.variable(&n, s)?.shape.tuple_width())
                    {
                        *dest = Shape::TupleOption(width);
                    }
                    return Ok(Value::Optional(None));
                }
                match self.container_method(m, true)? {
                    Some(Value::Array(row)) => Ok(Value::SomeTuple(row)),
                    Some(Value::Int(x)) => Ok(Value::Optional(Some(x))),
                    _ => Err(err(s, "キューの要素型が不正です")),
                }
            }
            Expr::MethodCall(m) if m.method == "unwrap" && m.args.is_empty() => {
                let Expr::MethodCall(inner) = &*m.receiver else {
                    return Err(err(s, "未対応の unwrap です"));
                };
                if ident(&inner.receiver).is_ok_and(|n| self.is_composite(&n, s))
                    || matches!(&*inner.receiver,Expr::Index(i) if ident(&i.expr).is_ok_and(|n| self.is_composite(&n,s)))
                {
                    let value = self
                        .composite_method(inner)?
                        .ok_or_else(|| err(s, "取り出す値がありません"))?;
                    let Value::Composite(mut c) = value else {
                        return Err(err(s, "取り出す値がありません"));
                    };
                    if c.form != Form::Some || c.items.len() != 1 {
                        return Err(err(s, "Option が必要です"));
                    }
                    let v = c.items.remove(0);
                    if inner.method == "pop_front" || inner.method == "pop_back" {
                        let (v, kind) = composite::owned_item(v);
                        if let Some(out) = shape {
                            *out = kind;
                        }
                        return Ok(v);
                    }
                    if let Some(out) = shape {
                        *out = if matches!(
                            inner.method.to_string().as_str(),
                            "get" | "front" | "back"
                        ) {
                            Shape::Reference
                        } else {
                            composite::item_kind(&v)
                        };
                    }
                    return Ok(v);
                }
                let value = self
                    .container_method(inner, true)?
                    .ok_or_else(|| err(s, "値がありません"))?;
                if let Some(dest) = shape {
                    if let Value::Array(a) = &value {
                        *dest = if inner.method == "peek" || inner.method == "get" {
                            Shape::RefTuple(a.len())
                        } else {
                            Shape::Tuple(a.len())
                        };
                    } else if inner.method == "peek"
                        || inner.method == "get"
                            && matches!(
                                self.variable(&ident(&inner.receiver)?, s)?.shape,
                                Shape::OrderedSet(_)
                            )
                    {
                        *dest = Shape::Reference;
                    }
                }
                Ok(value)
            }
            Expr::MethodCall(m)
                if m.method == "is_empty"
                    || m.method == "contains_key"
                    || matches!(&*m.receiver,Expr::Path(_) if matches!(self.variable(&ident(&m.receiver)?,s)?.shape,Shape::OrderedMap|Shape::OrderedSet(_)|Shape::Map | Shape::RefKeyMap|Shape::Heap|Shape::MinScalar|Shape::MinChars|Shape::MinRefChars|Shape::FirstReverse|Shape::MinPairs|Shape::Set|Shape::Record(_))) =>
            {
                let result = self
                    .container_method(m, false)?
                    .ok_or_else(|| err(s, "値を返す操作が必要です"))?;
                if m.method == "get" && matches!(result, Value::Optional(_)) {
                    if let Some(out) = shape.as_deref_mut() {
                        *out = Shape::RefOption
                    }
                }
                // An unpromoted map can also return None before the first insertion.
                if (m.method == "insert" || m.method == "remove")
                    && matches!(result, Value::Optional(None))
                {
                    if let Some(out) = shape {
                        let var = self.variable(&ident(&m.receiver)?, s)?;
                        *out = composite::missing_option(var);
                    }
                }
                Ok(result)
            }
            Expr::MethodCall(m) if m.method == "len" && m.args.is_empty() => {
                self.length(&m.receiver)
            }
            Expr::MethodCall(m) if m.method == "remove" => {
                let value = self.remove(m)?;
                if let (Some(dest), Value::Array(row)) = (shape, &value) {
                    *dest = Shape::Tuple(row.len());
                }
                Ok(value)
            }
            Expr::MethodCall(m) => Err(err(
                m.method.span(),
                format!(
                    "未対応のメソッドまたは引数です: .{}()（引数 {} 個）",
                    m.method,
                    m.args.len()
                ),
            )),
            _ => Err(err(
                s,
                "未対応の式です。式を小さな代入に分けて確認してください",
            )),
        }
    }
}
