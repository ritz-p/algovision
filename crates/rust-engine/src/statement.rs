use super::*;
use crate::eval::{args, int, math};
use syn::{BinOp, Stmt};

fn declared_char_option(pat: &Pat) -> Option<Shape> {
    use syn::{GenericArgument, PathArguments, Type};
    let Pat::Type(t) = pat else {
        return None;
    };
    let Type::Path(path) = &*t.ty else {
        return None;
    };
    let seg = path.path.segments.last()?;
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return None;
    };
    if seg.ident != "Option" || args.args.len() != 1 {
        return None;
    }
    match args.args.first()? {
        GenericArgument::Type(Type::Path(t)) if t.path.is_ident("char") => Some(Shape::CharOption),
        GenericArgument::Type(Type::Reference(r))
            if r.mutability.is_none()
                && matches!(&*r.elem,Type::Path(t) if t.path.is_ident("char")) =>
        {
            Some(Shape::RefCharOption)
        }
        _ => None,
    }
}

fn char_slice_type(ty: &syn::Type) -> bool {
    use syn::Type;
    let Type::Reference(r) = ty else { return false };
    let Type::Slice(slice) = &*r.elem else {
        return false;
    };
    r.mutability.is_none()
        && (matches!(&*slice.elem,Type::Path(p) if p.path.is_ident("char"))
            || matches!(&*slice.elem, Type::Infer(_)))
}

impl Machine<'_> {
    fn prepare_local(&mut self, pat: &Pat, expr: &Expr, s: Span) -> Result<(String, Variable)> {
        let (name, mutable) = binding(pat)?;
        let fixed = match expr {
            Expr::Array(_) | Expr::Repeat(_) => true,
            Expr::Path(p)
                if p.path.is_ident("None")
                    || self.constant(&p.path).is_some()
                    || numeric::constant(&p.path).is_some() =>
            {
                false
            }
            Expr::MethodCall(m)
                if m.method == "clone" && ident(clone_source(&m.receiver)).is_ok() =>
            {
                self.variable(&ident(clone_source(&m.receiver))?, s)?.fixed
            }
            Expr::Path(_) => self.variable(&ident(expr)?, s)?.fixed,
            _ => false,
        };
        self.pending = flow::expression(expr);
        let hint = match pat {
            Pat::Type(t) => scalars::binding_hint(&t.ty),
            _ => None,
        };
        let error = if let Pat::Type(t) = pat {
            scalars::error_hint(&t.ty)
        } else {
            None
        };
        // Constructor expansion emits typed temporaries. A shared scalar
        // argument is evaluated once and retains its dereferenceable shape.
        if let (Pat::Type(t), Expr::Reference(r)) = (pat, expr) {
            if let syn::Type::Reference(ty) = &*t.ty {
                if ty.mutability.is_none() && r.mutability.is_none() {
                    if let Ok(
                        k @ (calls::Kind::Int
                        | calls::Kind::UnsignedWide
                        | calls::Kind::Float
                        | calls::Kind::Character
                        | calls::Kind::Bool),
                    ) = calls::kind(&ty.elem)
                    {
                        let (value, actual) =
                            self.eval_shaped_with_hint(&r.expr, hint.as_deref())?;
                        let (value, _) = calls::checked(k, value, &actual, s)?;
                        return Ok((
                            name,
                            Variable {
                                value,
                                shape: Shape::Reference,
                                mutable,
                                fixed: true,
                            },
                        ));
                    }
                }
            }
        }
        let (value, mut shape) = match pat {
            Pat::Type(t) if matches!(&*t.ty, syn::Type::Tuple(_)) => {
                self.local_tuple(expr, scalars::tuple_annotation(&t.ty).as_deref())?
            }
            _ => self.typed_initializer(expr, hint.as_deref(), error)?,
        };
        if shape == Shape::Plain && matches!(value, Value::Optional(None)) {
            if let Some(declared) = declared_char_option(pat) {
                shape = declared;
            }
        }
        if let (Shape::OrderedSet(w), Pat::Type(t)) = (&mut shape, pat) {
            if let syn::Type::Path(p) = &*t.ty {
                let declared = btree::width(&p.path)?;
                if *w == 0 {
                    *w = declared;
                } else if declared != 0 && declared != *w {
                    return Err(err(s, "集合のキーの型が一致しません"));
                }
            }
        }
        if shape.is_deque() {
            if let Pat::Type(t) = pat {
                if let syn::Type::Path(p) = &*t.ty {
                    let declared = deque::kind(&p.path)?;
                    if shape == Shape::EmptyDeque {
                        shape = declared
                    } else if declared != Shape::EmptyDeque && declared != shape {
                        return Err(err(s, "VecDeque の要素型が一致しません"));
                    }
                }
            }
        }
        let value = if matches!(shape, Shape::Vacant(_))
            && matches!(&value,Value::Array(a) if a.is_empty())
        {
            composite::group(Form::Queue, vec![])
        } else {
            value
        };
        if shape == Shape::Plain
            && matches!(&value,Value::Array(a) if a.is_empty())
            && matches!(pat,Pat::Type(t) if matches!(&*t.ty, syn::Type::Path(p) if eval::explicit_char_vec(&p.path)))
        {
            shape = Shape::Chars;
        }
        let char_slice = matches!(shape, Shape::Chars | Shape::SharedChars)
            && matches!(pat,Pat::Type(t) if char_slice_type(&t.ty));
        if matches!(shape, Shape::Chars | Shape::SharedChars)
            && !char_slice
            && matches!(value, Value::Array(_))
            && matches!(pat, Pat::Type(t) if !eval::char_vec_type(&t.ty))
        {
            return Err(err(
                s,
                "文字配列の型には Vec<char> または &[char] を指定してください",
            ));
        }
        if char_slice {
            shape = Shape::SharedChars;
        }
        if matches!(expr, Expr::Path(_))
            && !fixed
            && shape == Shape::Plain
            && matches!(
                value,
                Value::Text(_) | Value::Array(_) | Value::Matrix { .. }
            )
        {
            let src = ident(expr)?;
            if self.variable(&src, s)?.shape == Shape::Plain {
                let owner = self.frames[self.base..]
                    .iter_mut()
                    .rev()
                    .find(|f| f.vars.contains_key(&src))
                    .unwrap();
                owner.moved.insert(src.clone());
                self.pending.moved = Some((src, owner.id));
            }
        }
        Ok((
            name,
            Variable {
                value,
                mutable,
                fixed,
                shape,
            },
        ))
    }
    pub fn block(&mut self, b: &syn::Block, tail: bool) -> Result<()> {
        self.statements(&b.stmts, tail)
    }
    pub(super) fn statements(&mut self, stmts: &[Stmt], tail: bool) -> Result<()> {
        for c in local_constants(stmts)? {
            let id = &c.ident;
            let ty = &c.ty;
            let pat = Pat::Type(syn::parse_quote_spanned!(c.span()=>#id:#ty));
            let (name, value) = self.prepare_local(&pat, &c.expr, c.span())?;
            self.bind_local(name.clone(), value, c.span())?;
            // A nested fn sees block items but cannot capture the caller's locals.
            let scope =
                stmts[0].span().byte_range().start..stmts.last().unwrap().span().byte_range().end;
            self.frames
                .last_mut()
                .unwrap()
                .constant_scopes
                .insert(name.clone(), scope);
            if let Some(kind) = scalars::declared_integer(ty) {
                self.frames
                    .last_mut()
                    .unwrap()
                    .integer_types
                    .insert(name, kind);
            }
        }
        for (index, stmt) in stmts.iter().enumerate() {
            if matches!(stmt, Stmt::Item(syn::Item::Fn(_) | syn::Item::Const(_)))
                || matches!(stmt,Stmt::Item(syn::Item::Use(u)) if input::allowed(&u.tree))
            {
                continue;
            }
            let s = stmt.span();
            self.pending = Inputs::default();
            self.emit(s, Action::LineExecuted)?;
            match stmt {
                Stmt::Local(l) => {
                    let init = l
                        .init
                        .as_ref()
                        .filter(|i| i.diverge.is_none())
                        .ok_or_else(|| err(s, "未対応: let には初期値を指定してください"))?;
                    if self.move_entry(&l.pat, &init.expr, s)? {
                        continue;
                    }
                    if let Expr::MethodCall(m) = &*init.expr {
                        if m.method == "or_insert" || m.method == "or_default" {
                            if let Some(item) = self.mutable_entry(&init.expr)? {
                                self.bind_entry(&item, &l.pat, true)?;
                                continue;
                            }
                        }
                        if m.method == "unwrap" && m.args.is_empty() {
                            if let Some(item) = self.mutable_entry(&m.receiver)? {
                                self.bind_entry(&item, &l.pat, true)?;
                                continue;
                            }
                        }
                    }
                    if let Expr::Closure(closure) = &*init.expr {
                        self.bind_closure(&l.pat, closure)?;
                        continue;
                    }
                    if matches!(l.pat, Pat::Wild(_)) {
                        self.initializer(&init.expr)?;
                        continue;
                    }
                    if matches!(&*init.expr,Expr::MethodCall(m) if m.method=="windows") {
                        if let Some(w) = self.window_source(&init.expr)? {
                            let (name, _) = binding(&l.pat)?;
                            self.frames.last_mut().unwrap().windows.insert(name, w);
                            continue;
                        }
                    }
                    if let Pat::TupleStruct(t) = &l.pat {
                        if t.path.is_ident("__av_vec_fields") {
                            let Expr::Tuple(values) = &*init.expr else {
                                return Err(err(s, "フィールドの初期値が必要です"));
                            };
                            if values.elems.len() != t.elems.len() {
                                return Err(err(s, "フィールド数が一致しません"));
                            }
                            let mut staged = Vec::new();
                            for (pat, expr) in t.elems.iter().zip(&values.elems) {
                                let (name, variable) = self.prepare_local(pat, expr, pat.span())?;
                                staged.push((
                                    name,
                                    variable,
                                    pat.span(),
                                    std::mem::take(&mut self.pending),
                                ));
                            }
                            for (name, variable, span, inputs) in staged {
                                self.pending = inputs;
                                self.bind_local(name, variable, span)?;
                            }
                            continue;
                        }
                        if t.path.is_ident("Reverse") && t.elems.len() == 1 {
                            if let Pat::Tuple(pattern) = &t.elems[0] {
                                let (value, kind) = self.initializer(&init.expr)?;
                                if matches!(value, Value::Composite(_)) {
                                    let peek = kind == Shape::Reference;
                                    let borrowed = matches!(&*init.expr,Expr::MethodCall(u) if matches!(&*u.receiver,Expr::MethodCall(pop) if ident(&pop.receiver).is_ok_and(|n|self.variable(&n,s).is_ok_and(|v|v.shape==Shape::MinRefChars))));
                                    if (peek || borrowed) && pattern.elems.len() == 2 {
                                        let Value::Composite(c) = value else {
                                            unreachable!()
                                        };
                                        for (i, (p, v)) in
                                            pattern.elems.iter().zip(c.items).enumerate()
                                        {
                                            self.bind_composite(p, v, peek || i == 0, true)?;
                                        }
                                    } else {
                                        self.bind_composite(&t.elems[0], value, false, true)?;
                                    }
                                    continue;
                                }
                                let (
                                    Value::Array(pair),
                                    kind @ (Shape::Tuple(2) | Shape::RefTuple(2)),
                                ) = (value, kind)
                                else {
                                    return Err(err(s, "Reverse((d,u)) が必要です"));
                                };
                                self.unpack_items(pattern, &pair, kind == Shape::RefTuple(2))?;
                                continue;
                            }
                        }
                    }
                    let (local_pat, declared) = if let Pat::Type(t) = &l.pat {
                        (&*t.pat, scalars::tuple_annotation(&t.ty))
                    } else {
                        (&l.pat, None)
                    };
                    if let Pat::Tuple(pattern) = local_pat {
                        self.pending = flow::expression(&init.expr);
                        let init_value = self.local_tuple(&init.expr, declared.as_deref())?;
                        // Snapshot widths before a binding shadows one of the source names.
                        let widths = declared.or_else(|| self.tuple_widths(&init.expr));
                        if let (Value::Composite(_), _) = &init_value {
                            self.bind_composite(
                                local_pat,
                                init_value.0,
                                init_value.1 == Shape::Reference,
                                true,
                            )?;
                        } else {
                            let (
                                Value::Array(values),
                                kind @ (Shape::Tuple(_) | Shape::RefTuple(_)),
                            ) = init_value
                            else {
                                return Err(err(s, "タプルが必要です"));
                            };
                            if let Some(path) = flow::binding_source(&init.expr) {
                                self.capture_row(&ident(path)?);
                            }
                            self.unpack_items(
                                pattern,
                                &values,
                                matches!(kind, Shape::RefTuple(_)),
                            )?;
                        }
                        if let Some(widths) = widths {
                            let frame = self.frames.last_mut().unwrap();
                            for (p, width) in pattern.elems.iter().zip(widths) {
                                let p = if let Pat::Reference(r) = p {
                                    &*r.pat
                                } else {
                                    p
                                };
                                if let (Pat::Ident(id), Some(ty)) = (p, width) {
                                    frame.integer_types.insert(id.ident.to_string(), ty);
                                }
                            }
                        }
                        continue;
                    }
                    let fixed_rows = self.fixed_inner(&init.expr);
                    let (name, mut variable) = self.prepare_local(&l.pat, &init.expr, s)?;
                    if variable.shape == Shape::SharedChars {
                        variable.shape = Shape::Chars;
                        self.bind_local(name.clone(), variable, s)?;
                        self.frames.last_mut().unwrap().shared_slices.insert(name);
                    } else {
                        let ty = if let Pat::Type(t) = &l.pat {
                            scalars::declared_integer(&t.ty)
                        } else {
                            None
                        }
                        .or_else(|| self.number_type(&init.expr));
                        let error = if let Pat::Type(t) = &l.pat {
                            scalars::error_hint(&t.ty)
                        } else {
                            None
                        }
                        .or_else(|| self.error_type(&init.expr));
                        let fields = declared.or_else(|| self.tuple_widths(&init.expr));
                        self.bind_local(name.clone(), variable, s)?;
                        if fixed_rows {
                            self.frames
                                .last_mut()
                                .unwrap()
                                .fixed_rows
                                .insert(name.clone());
                        }
                        if let Some(fields) = fields {
                            self.frames
                                .last_mut()
                                .unwrap()
                                .tuple_types
                                .insert(name.clone(), fields);
                        }
                        if let Some(error) = error {
                            self.frames
                                .last_mut()
                                .unwrap()
                                .error_types
                                .insert(name.clone(), error);
                        }
                        if let Some(kind) = ty {
                            self.frames
                                .last_mut()
                                .unwrap()
                                .integer_types
                                .insert(name, kind);
                        }
                    }
                }
                Stmt::Expr(e, semi) => {
                    self.statement(e, tail && semi.is_none() && index + 1 == stmts.len())?
                }
                Stmt::Macro(m) if input::macro_path(&m.mac.path) => self.input_macro(&m.mac)?,
                Stmt::Macro(m)
                    if m.mac.path.is_ident("println") || m.mac.path.is_ident("print") =>
                {
                    self.print(&m.mac)?
                }
                _ => return Err(err(s, "未対応の文です")),
            }
            if self.control.is_some() || self.returning.is_some() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn scoped(
        &mut self,
        b: &syn::Block,
        counter: Option<(&Pat, i128, Option<i128>)>,
        tail: bool,
    ) -> Result<()> {
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        if let Some((p, i, ordinal)) = counter {
            if let Some(k) = ordinal {
                let p = if let Pat::Reference(r) = p {
                    &*r.pat
                } else {
                    p
                };
                let Pat::Tuple(t) = p else {
                    return Err(err(p.span(), "enumerate には (位置, 値) が必要です"));
                };
                self.unpack(t, &[k, i])?;
            } else if !matches!(p, Pat::Wild(_)) {
                let p = if let Pat::Reference(r) = p {
                    &*r.pat
                } else {
                    p
                };
                let (name, mutable) = binding(p)?;
                self.declare(
                    name,
                    Variable {
                        value: Value::Int(i),
                        mutable,
                        fixed: false,
                        shape: Shape::Plain,
                    },
                    p.span(),
                )?;
            }
        }
        self.block(b, tail)?;
        let frame = self
            .frames
            .pop()
            .ok_or_else(|| err(b.span(), "スコープがありません"))?;
        if !frame.vars.is_empty() {
            self.emit(b.brace_token.span.close(), Action::ScopeExited)?;
            if let Some(ev) = self.events.last_mut() {
                ev.scope = frame.id
            }
        }
        Ok(())
    }
    pub(super) fn statement(&mut self, e: &Expr, tail: bool) -> Result<()> {
        let s = e.span();
        if !matches!(
            e,
            Expr::If(_) | Expr::While(_) | Expr::Block(_) | Expr::ForLoop(_)
        ) {
            self.pending = flow::expression(e);
        }
        match e {
            Expr::Match(m) => {
                self.choose(m, Some(tail), None, None)?;
            }
            Expr::Break(b) if b.label.is_none() && b.expr.is_none() => {
                self.control = Some(Control::Break)
            }
            Expr::Continue(c) if c.label.is_none() => self.control = Some(Control::Continue),
            Expr::Loop(l) if l.label.is_none() => {
                self.emit(s, Action::LoopStarted { depth: 1 })?;
                loop {
                    self.emit(s, Action::LoopIteration)?;
                    self.scoped(&l.body, None, false)?;
                    if self.end_iteration() {
                        break;
                    }
                }
            }
            Expr::ForLoop(f) => {
                if matches!(&*f.expr, Expr::Range(_)) {
                    self.pending = flow::expression(&f.expr);
                }
                return self.iterate(f);
            }
            Expr::While(w) if matches!(&*w.cond, Expr::Let(_)) => {
                let (pat, call) = super::containers::queue_loop(w).ok_or_else(|| {
                    err(
                        s,
                        "while let は Some(x) = queue.pop_front() / pop_back() / heap.pop() / lines.next() / map.get(&key) / map.remove(&key) に対応しています",
                    )
                })?;
                if (call.method == "next" || call.method == "next_back")
                    && ident(&call.receiver).is_ok_and(|n| {
                        self.variable(&n, s)
                            .is_ok_and(|v| matches!(v.shape, Shape::RangeCursor(_)))
                    })
                {
                    return self.range_loop(w, pat, call);
                }
                if call.method == "next" {
                    if !self.is_lines(&call.receiver) {
                        return Err(err(s, "lines() のイテレータが必要です"));
                    }
                    self.writable(&ident(&call.receiver)?, s)?;
                    return self.lines_loop(pat, &w.body, s, false);
                }
                if call.method == "pop" && matches!(&*call.receiver, Expr::Index(_)) {
                    self.emit(s, Action::LoopStarted { depth: 1 })?;
                    loop {
                        self.pending = Inputs::default();
                        let mut k = Shape::Plain;
                        let Some(Value::Optional(v)) = self.row_operation(call, Some(&mut k))?
                        else {
                            return Err(err(s, "pop できる行が必要です"));
                        };
                        self.emit(
                            w.cond.span(),
                            Action::ConditionEvaluated {
                                result: v.is_some(),
                            },
                        )?;
                        let Some(x) = v else { break };
                        let outer = self.guard.replace(self.events.len());
                        self.emit(s, Action::LoopIteration)?;
                        let value = match k {
                            Shape::CharOption => eval::character(x, s)?,
                            Shape::BoolOption => Value::Bool(x != 0),
                            _ => Value::Int(x),
                        };
                        self.push_binding(pat, value)?;
                        self.block(&w.body, false)?;
                        self.leave_binding(s)?;
                        if self.returning.is_none() {
                            self.guard = outer;
                        }
                        if self.end_iteration() {
                            break;
                        }
                    }
                    return Ok(());
                }
                let name = ident(&call.receiver)?;
                if self.is_composite(&name, s) {
                    if (call.method == "get" || call.method == "remove")
                        && !matches!(&self.variable(&name,s)?.value,Value::Composite(c) if c.form==Form::Map)
                    {
                        return Err(err(s, "while let の get / remove にはマップが必要です"));
                    }
                    let borrowed = call.method == "get";
                    self.emit(s, Action::LoopStarted { depth: 1 })?;
                    loop {
                        let v = self
                            .composite_method(call)?
                            .ok_or_else(|| err(s, "取り出し操作が必要です"))?;
                        let result = matches!(&v,Value::Composite(c) if c.form==Form::Some);
                        self.emit(w.cond.span(), Action::ConditionEvaluated { result })?;
                        let Value::Composite(mut c) = v else {
                            break;
                        };
                        if !result || c.items.len() != 1 {
                            return Err(err(s, "Option が必要です"));
                        }
                        self.emit(s, Action::LoopIteration)?;
                        self.note(&name, None);
                        self.start_item(pat, None)?;
                        let value = c.items.remove(0);
                        self.bind_composite(pat, value, borrowed, false)?;
                        self.block(&w.body, false)?;
                        self.leave_binding(w.body.brace_token.span.close())?;
                        if self.end_iteration() {
                            break;
                        }
                    }
                    return Ok(());
                }
                let shape = &self.writable(&name, s)?.shape;
                let pair = matches!(pat,Pat::TupleStruct(t) if t.path.segments.last().is_some_and(|n|n.ident=="Reverse"));
                if pair
                    && call.method == "pop"
                    && matches!(
                        shape,
                        Shape::Heap | Shape::MinPairs | Shape::MinChars | Shape::MinRefChars
                    )
                {
                    return self.priority_loop(w, pat, call, &name);
                }
                if !(call.method == "pop"
                    && matches!(shape, Shape::Heap | Shape::MinScalar | Shape::FirstReverse)
                    || matches!(call.method.to_string().as_str(), "pop_front" | "pop_back")
                        && shape.is_deque()
                    || matches!(call.method.to_string().as_str(), "pop_first" | "pop_last")
                        && matches!(shape, Shape::OrderedSet(_) | Shape::OrderedMap))
                {
                    return Err(err(
                        s,
                        "VecDeque、BTreeSet または BinaryHeap の取り出しが必要です",
                    ));
                }
                self.emit(s, Action::LoopStarted { depth: 1 })?;
                loop {
                    self.pending = flow::expression(&w.cond);
                    self.note(&name, None);
                    let result = !self.array(&name, s)?.is_empty();
                    self.emit(w.cond.span(), Action::ConditionEvaluated { result })?;
                    if !result {
                        break;
                    }
                    let outer = self.guard.replace(self.events.len());
                    self.pending = Inputs::default();
                    let Some(value) = self.container_method(call, true)? else {
                        return Err(err(s, "キューの値を取り出せません"));
                    };
                    self.emit(s, Action::LoopIteration)?;
                    match value {
                        Value::Int(v) => self.scoped(&w.body, Some((pat, v, None)), false)?,
                        Value::Array(pair) => self.pair_body(pat, pair, &w.body)?,
                        _ => return Err(err(s, "キューの要素型が不正です")),
                    }
                    if self.returning.is_none() {
                        self.guard = outer;
                    }
                    if self.end_iteration() {
                        break;
                    }
                }
            }
            Expr::While(w) => {
                self.emit(s, Action::LoopStarted { depth: 1 })?;
                while self.condition(&w.cond)? {
                    let outer = self.guard.replace(self.events.len());
                    self.emit(s, Action::LoopIteration)?;
                    self.scoped(&w.body, None, false)?;
                    if self.returning.is_none() {
                        self.guard = outer;
                    }
                    if self.end_iteration() {
                        break;
                    }
                }
            }
            Expr::If(i) => {
                let take = self.condition(&i.cond)?;
                let outer = self.guard.replace(self.events.len());
                if take {
                    self.scoped(&i.then_branch, None, tail)?
                } else if let Some((_, branch)) = &i.else_branch {
                    self.statement(branch, tail)?
                }
                if self.returning.is_none() {
                    self.guard = outer;
                }
            }
            Expr::Block(b) => self.scoped(&b.block, None, tail)?,
            Expr::Return(r) => {
                let value = r.expr.as_ref().map(|e| self.return_value(e)).transpose()?;
                self.returning = Some((s, value));
            }
            _ if tail => {
                let value = self.return_value(e)?;
                self.returning = Some((s, Some(value)));
            }
            Expr::Call(c) => {
                self.call(c)?;
            }
            Expr::Assign(a) => self.assign(&a.left, &a.right, None)?,
            Expr::Binary(b)
                if matches!(
                    b.op,
                    BinOp::AddAssign(_)
                        | BinOp::SubAssign(_)
                        | BinOp::MulAssign(_)
                        | BinOp::DivAssign(_)
                        | BinOp::RemAssign(_)
                        | BinOp::BitAndAssign(_)
                        | BinOp::BitOrAssign(_)
                        | BinOp::BitXorAssign(_)
                        | BinOp::ShlAssign(_)
                        | BinOp::ShrAssign(_)
                ) =>
            {
                self.assign(&b.left, &b.right, Some(&b.op))?
            }
            Expr::MethodCall(m) => self.method(m)?,
            Expr::Macro(m) if input::macro_path(&m.mac.path) => self.input_macro(&m.mac)?,
            Expr::Macro(m) if m.mac.path.is_ident("println") || m.mac.path.is_ident("print") => {
                self.print(&m.mac)?
            }
            _ => {
                return Err(err(
                    s,
                    "未対応の構文です。ラベルや値付き break は使用できません",
                ))
            }
        }
        Ok(())
    }
    fn assign(&mut self, left: &Expr, right: &Expr, op: Option<&BinOp>) -> Result<()> {
        let s = left.span();
        if op.is_none() {
            self.pending = flow::expression(right);
            if let Expr::Tuple(t) = left {
                let types = t
                    .elems
                    .iter()
                    .map(|e| self.number_type(e))
                    .collect::<Vec<_>>();
                let (v, kind) = self.local_tuple(right, Some(&types))?;
                let Value::Array(items) = v else {
                    return Err(err(s, "整数タプルが必要です"));
                };
                if !matches!(kind, Shape::Tuple(_)) || items.len() != t.elems.len() {
                    return Err(err(s, "タプルの要素数を確認してください"));
                }
                let inputs = self.pending.clone();
                for (i, (dst, x)) in t.elems.iter().zip(items).enumerate() {
                    if matches!(dst, Expr::Infer(_)) {
                        continue;
                    }
                    let name = ident(dst)?;
                    let var = self.writable(&name, dst.span())?;
                    if !matches!(var.value, Value::Int(_)) || var.shape != Shape::Plain {
                        return Err(err(dst.span(), "整数変数が必要です"));
                    }
                    var.value = Value::Int(x);
                    self.pending = inputs.clone();
                    if let Some(origins) = inputs.cells.get(i) {
                        self.pending.inputs.clone_from(origins)
                    }
                    self.pending.cells.clear();
                    self.emit(
                        dst.span(),
                        Action::VariableChanged {
                            name,
                            value: Value::Int(x),
                        },
                    )?;
                }
                return Ok(());
            }
            if let Ok(n) = ident(left) {
                if !self.reference_param(&n)
                    && matches!(
                        self.variable(&n, s)?.shape,
                        Shape::Map
                            | Shape::RefKeyMap
                            | Shape::Composite
                            | Shape::Vacant(_)
                            | Shape::OrderedMap
                            | Shape::OrderedSet(_)
                            | Shape::Set
                            | Shape::Heap
                            | Shape::EmptyDeque
                            | Shape::Deque
                            | Shape::TupleDeque(_)
                            | Shape::Tuple(_)
                    )
                {
                    return self.assign_collection(n, right, s);
                }
            }
            if let Expr::Unary(u) = left {
                if matches!(u.op, syn::UnOp::Deref(_)) {
                    if let Ok(n) = ident(&u.expr) {
                        if self.reference_param(&n)
                            && self.variable(&n, s)?.shape != Shape::Reference
                        {
                            return self.assign_collection(n, right, s);
                        }
                    }
                }
            }
        }
        if matches!(op, Some(BinOp::AddAssign(_))) {
            let (target, deref) = match left {
                Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => (&*u.expr, true),
                _ => (left, false),
            };
            if let Ok(name) = ident(target) {
                if deref == self.reference_param(&name)
                    && matches!(self.variable(&name, s)?.value, Value::Text(_))
                {
                    let rhs = if let Expr::Reference(r) = right {
                        &*r.expr
                    } else {
                        right
                    };
                    let suffix = self.text_value(rhs)?;
                    self.note(&name, None);
                    let Value::Text(mut t) = self.variable(&name, s)?.value.clone() else {
                        unreachable!()
                    };
                    t.push_str(&suffix);
                    let value = self.checked_text(t, s)?;
                    let dst = if deref {
                        self.writable(&name, s)?
                    } else {
                        self.writable_binding(&name, s)?
                    };
                    dst.value = value.clone();
                    return self.emit(s, Action::VariableChanged { name, value });
                }
            }
        }
        let expected = self.number_type(left).map(scalars::IntType::name);
        let error = self.error_type(left);
        let prev = std::mem::replace(&mut self.frames[self.base].expected_error, error);
        let (mut value, rhs_shape) = self.eval_shaped_with_hint(right, expected.as_deref())?;
        self.frames[self.base].expected_error = prev;
        if op.is_none() {
            if let Ok(n) = ident(left) {
                if let Some(frame) = self.frames[self.base..]
                    .iter_mut()
                    .rev()
                    .find(|f| f.vars.contains_key(&n))
                {
                    frame.moved.remove(&n);
                }
            }
        }
        if let Expr::Unary(u) = left {
            if let (syn::UnOp::Deref(_), Expr::MethodCall(m)) = (&u.op, &*u.expr) {
                let (name, index) = self.entry_slot(m)?;
                if self.is_composite(&name, s) {
                    let mut v = int(value, s)?;
                    if let Some(op) = op {
                        let old = int(self.composite_read(&name, index, s)?, s)?;
                        v = math(op, old, v, s)?;
                    }
                    self.composite_mut(&name, s)?.items[index] = Value::Int(v);
                    return self.commit_composite(&name, s);
                }
                let mut v = int(value, s)?;
                if let Some(op) = op {
                    let old = self.iter_read(&name, index, s)?;
                    self.pending.operands = Some([old, v]);
                    v = math(op, old, v, s)?;
                }
                let Value::Array(data) = &mut self.writable(&name, s)?.value else {
                    unreachable!()
                };
                data[index] = v;
                return self.emit(
                    s,
                    Action::ArrayWrite {
                        name,
                        index,
                        value: Some(v),
                    },
                );
            }
        }
        if let Expr::Index(i) = left {
            if let Ok(n) = ident(&i.expr) {
                if op.is_none()
                    && self.segment_name(&i.expr).is_some()
                    && matches!(value, Value::Array(_))
                {
                    if matches!(&value,Value::Array(a) if !a.is_empty()) {
                        self.infer_empty_row(&n, &rhs_shape, s)?;
                    }
                    if self.row_kind(&n, s)? != rhs_shape
                        && !(rhs_shape == Shape::Plain
                            && matches!(&value,Value::Array(a) if a.is_empty()))
                    {
                        return Err(err(s, "行の型が一致しません"));
                    }
                    let r = self.index(&i.index)?;
                    if let Value::Array(row) = value {
                        if let Some(src) = flow::binding_source(right) {
                            self.capture_row(&ident(src)?);
                        }
                        return self.replace_row(&n, r, row, s);
                    }
                }
                if self.is_composite(&n, s) {
                    let k = self.composite_index(&n, &i.index, s)?;
                    let c = self.composite_mut(&n, s)?;
                    if op.is_some()
                        || c.form != Form::Vector
                        || !c
                            .items
                            .get(k)
                            .is_some_and(|old| composite::same_kind(old, &value))
                    {
                        return Err(err(s, "要素型または添字が不正です"));
                    }
                    c.items[k] = value;
                    return self.commit_composite(&n, s);
                }
            }
        }
        if matches!(left, Expr::Index(_) | Expr::Field(_)) {
            let operands = self.pending.operands;
            let (name, index) = match left {
                Expr::Index(i) => self.cell(i)?,
                Expr::Field(f) => {
                    if let Expr::Index(row) = &*f.base {
                        self.row_field(row, &f.member)?
                    } else {
                        self.field(f)?
                    }
                }
                _ => unreachable!(),
            };
            self.pending.operands = operands;
            let mut v = match self.variable(&name, s)?.shape {
                Shape::Bools | Shape::Cube(_, _, true) | Shape::Segments(RowKind::Bools, _) => {
                    match value {
                        Value::Bool(b)
                            if matches!(
                                op,
                                None | Some(
                                    BinOp::BitAndAssign(_)
                                        | BinOp::BitOrAssign(_)
                                        | BinOp::BitXorAssign(_)
                                )
                            ) =>
                        {
                            i128::from(b)
                        }
                        _ => return Err(err(s, "bool の要素には真偽値が必要です")),
                    }
                }
                Shape::Map | Shape::RefKeyMap | Shape::OrderedMap => {
                    return Err(err(s, "HashMap の更新は insert を使用してください"))
                }
                Shape::Chars | Shape::Segments(RowKind::Chars, _) => match value {
                    Value::Character(c) if op.is_none() => c as i128,
                    _ => return Err(err(s, "Chars の要素には文字を代入してください")),
                },
                _ => int(value, s)?,
            };
            if op.is_some() {
                self.note(&name, Some(index));
            }
            let (Value::Array(a) | Value::Matrix { data: a, .. }) =
                &mut self.writable(&name, s)?.value
            else {
                return Err(err(s, "配列が必要です"));
            };
            let elem = a.get_mut(index).ok_or_else(|| err(s, "配列の範囲外です"))?;
            let args = [*elem, v];
            if let Some(op) = op {
                v = math(op, *elem, v, s)?
            }
            *elem = v;
            if op.is_some() {
                self.pending.operands = Some(args);
            }
            self.emit(
                s,
                Action::ArrayWrite {
                    name,
                    index,
                    value: Some(v),
                },
            )
        } else {
            let name = if let Expr::Unary(u) = left {
                let n = ident(&u.expr)?;
                if !matches!(u.op, syn::UnOp::Deref(_))
                    || self.variable(&n, s)?.shape != Shape::Reference
                {
                    return Err(err(s, "参照引数が必要です"));
                }
                n
            } else {
                let n = ident(left)?;
                if !matches!(
                    self.variable(&n, s)?.shape,
                    Shape::Plain
                        | Shape::Mint
                        | Shape::BoolOption
                        | Shape::RefBoolOption
                        | Shape::RefCharOption
                        | Shape::Chars
                        | Shape::CharOption
                        | Shape::RefOption
                        | Shape::RefVacant(_)
                        | Shape::RefTupleOption(_)
                        | Shape::TupleOption(_)
                        | Shape::TupleVec(_)
                ) {
                    return Err(err(
                        s,
                        "参照は * で変更し、コンテナは専用メソッドで更新してください",
                    ));
                }
                n
            };
            if op.is_some() {
                self.note(&name, None);
            }
            if let (Some(op), Value::Float(a), Value::Float(b)) =
                (op, &self.variable(&name, s)?.value, &value)
            {
                value = numeric::float_math(op, *a, *b, s)?;
            } else if let Some(op) = op {
                let a = int(self.variable(&name, s)?.value.clone(), s)?;
                let b = int(value, s)?;
                value = Value::Int(if self.variable(&name, s)?.shape == Shape::Mint {
                    contest_libs::calculate(op, a, b, s)?
                } else {
                    math(op, a, b, s)?
                });
                self.pending.operands = Some([a, b]);
            }
            if self.is_shared_slice(&name) != (rhs_shape == Shape::SharedChars) {
                return Err(err(s, "文字の共有スライスと所有する配列は区別してください"));
            }
            let mut rhs_shape = if rhs_shape == Shape::SharedChars {
                Shape::Chars
            } else {
                rhs_shape
            };
            let var = self.writable_binding(&name, s)?;
            if let (
                Value::Matrix { cols, data: old },
                Value::Array(data),
                Shape::Segments(k, offsets),
            ) = (&var.value, &value, &rhs_shape)
            {
                if data.len() == old.len() && offsets.windows(2).all(|w| w[1] - w[0] == *cols) {
                    let kind = match k {
                        RowKind::Numbers => Shape::Plain,
                        RowKind::Chars => Shape::Chars,
                        RowKind::Bools => Shape::Bools,
                        _ => return Err(err(s, "行の型が異なります")),
                    };
                    let Value::Array(data) = value else {
                        unreachable!()
                    };
                    value = Value::Matrix { data, cols: *cols };
                    rhs_shape = kind;
                }
            }
            match (&var.shape, &rhs_shape) {
                (Shape::TupleVec(w), Shape::TupleVec(other)) if w == other => (),
                (Shape::TupleVec(_), Shape::Plain) if matches!(&value,Value::Array(a) if a.is_empty()) =>
                    {}
                (Shape::Plain, Shape::TupleVec(w))
                    if !var.fixed && matches!(&var.value,Value::Array(a) if a.is_empty()) =>
                {
                    var.shape = Shape::TupleVec(*w)
                }
                (Shape::TupleVec(_), _) | (_, Shape::TupleVec(_)) => {
                    return Err(err(s, "タプル配列の要素型が一致しません"))
                }
                _ => (),
            }
            // None must not erase an established integer payload type.
            if var.shape == Shape::Plain
                && matches!(var.value, Value::Optional(Some(_)))
                && rhs_shape == Shape::Plain
                && matches!(value, Value::Optional(None))
            {
                var.shape = Shape::Vacant(Box::new(Value::Int(0)));
            }
            if var.shape.char_option()
                || var.shape.bool_option()
                || rhs_shape.char_option()
                || rhs_shape.bool_option()
            {
                if var.shape == Shape::Plain && matches!(var.value, Value::Optional(None)) {
                    var.shape = rhs_shape.clone();
                }
                if var.shape != rhs_shape
                    && !(rhs_shape == Shape::Plain && matches!(value, Value::Optional(None)))
                {
                    return Err(err(s, "Option の要素型が異なります"));
                }
            }
            if matches!(var.shape, Shape::RefOption | Shape::RefVacant(_)) {
                if !(matches!(rhs_shape, Shape::RefOption | Shape::RefVacant(_))
                    || matches!(value, Value::Optional(None)) && rhs_shape == Shape::Plain)
                {
                    return Err(err(s, "参照を含む Option が必要です"));
                }
            } else if matches!(var.value, Value::Optional(None))
                && matches!(rhs_shape, Shape::RefOption | Shape::RefVacant(_))
            {
                var.shape = rhs_shape.clone();
            }
            if matches!(var.shape, Shape::TupleOption(_) | Shape::RefTupleOption(_)) {
                if !(matches!(value, Value::Optional(None)) && rhs_shape == Shape::Plain
                    || rhs_shape == var.shape)
                {
                    return Err(err(s, "タプルの型が一致しません"));
                }
            } else if matches!(var.value, Value::Optional(None))
                && matches!(rhs_shape, Shape::TupleOption(_) | Shape::RefTupleOption(_))
            {
                var.shape = rhs_shape.clone();
            }
            // Some(&T) is a tagged composite while None uses the scalar option
            // representation. Keep a default for T even for an explicit None.
            let mut ref_option = false;
            if matches!(var.shape, Shape::RefOption | Shape::RefVacant(_)) {
                let payload = |v: &Value, kind: &Shape| -> Option<Box<Value>> {
                    if let Shape::RefVacant(default) = kind {
                        return Some(default.clone());
                    }
                    if matches!(v,Value::Composite(c) if c.form==Form::Some) {
                        if let Shape::Vacant(default) = composite::vacant_shape(v, kind) {
                            return Some(default);
                        }
                    }
                    None
                };
                let prev = payload(&var.value, &var.shape);
                let next = payload(&value, &rhs_shape);
                if matches!((&prev,&next),(Some(a),Some(b)) if !composite::same_kind(a,b)) {
                    return Err(err(s, "Option の要素型が異なります"));
                }
                if let Some(default) = next.or(prev) {
                    if matches!(value, Value::Optional(Some(_)))
                        || matches!(var.value, Value::Optional(Some(_)))
                    {
                        return Err(err(s, "Option の要素型が異なります"));
                    }
                    ref_option = true;
                    var.shape = if matches!(value, Value::Optional(None)) {
                        Shape::RefVacant(default)
                    } else {
                        Shape::RefOption
                    };
                }
            }
            let tuple_option = matches!(
                (&var.value, &value),
                (Value::SomeTuple(_), Value::Optional(None))
                    | (Value::Optional(None), Value::SomeTuple(_))
            );
            if !tuple_option
                && !ref_option
                && std::mem::discriminant(&var.value) != std::mem::discriminant(&value)
            {
                return Err(err(s, "代入する値の型が異なります"));
            }
            if matches!((&var.value, &value), (Value::Array(_), Value::Array(_)))
                && (var.shape == Shape::Chars || rhs_shape == Shape::Chars)
                && var.shape != rhs_shape
            {
                if var.shape == Shape::Plain
                    && !var.fixed
                    && matches!(&var.value,Value::Array(v) if v.is_empty())
                {
                    var.shape = Shape::Chars;
                } else if !(var.shape == Shape::Chars
                    && !var.fixed
                    && rhs_shape == Shape::Plain
                    && matches!(&value,Value::Array(v) if v.is_empty()))
                {
                    return Err(err(s, "文字配列の型が一致しません"));
                }
            }
            if let (Value::Array(a), Value::Array(b)) = (&var.value, &value) {
                if var.fixed && a.len() != b.len() {
                    return Err(err(s, "固定長配列の長さを変更できません"));
                }
            }
            if let Value::Matrix { data, cols } = &value {
                if var.shape != rhs_shape
                    || !matches!(&var.value,Value::Matrix{data:old,cols:width} if cols==width&&data.len()==old.len())
                {
                    return Err(err(s, "行列の型または大きさが一致しません"));
                }
            }
            var.value = value.clone();
            self.emit(
                s,
                Action::VariableChanged {
                    name: name.clone(),
                    value,
                },
            )?;
            self.update_entry(&name, s)
        }
    }
    fn method(&mut self, m: &syn::ExprMethodCall) -> Result<()> {
        if self.range_step(m, None)?.is_some() {
            return Ok(());
        }
        if m.method == "union" && self.union_method(m)?.is_some() {
            return Ok(());
        }
        if m.method == "for_each" && m.args.len() == 1 {
            if let (Expr::MethodCall(it), Expr::Closure(c)) = (&*m.receiver, &m.args[0]) {
                if it.method == "iter_mut" && it.args.is_empty() && c.inputs.len() == 1 {
                    if c.capture.is_some() || c.asyncness.is_some() {
                        return Err(err(
                            c.span(),
                            "for_each は move と async に対応していません",
                        ));
                    }
                    let body = match &*c.body {
                        Expr::Block(b) => b.block.clone(),
                        other => syn::parse_quote!({ #other; }),
                    };
                    return self.mutable_items(&it.receiver, &c.inputs[0], &body, false, true);
                }
            }
        }
        if m.method == "split_off" {
            self.eval(&Expr::MethodCall(m.clone()))?;
            return Ok(());
        }
        if self.row_operation(m, None)?.is_some() {
            return Ok(());
        }
        if self.window_method(m)?.is_some() || self.composite_method(m)?.is_some() {
            return Ok(());
        }
        if let Some(call) = self.record_call(m) {
            self.call(&call)?;
            return Ok(());
        }
        if matches!(m.method.to_string().as_str(), "or_insert" | "or_default") {
            self.entry_slot(m)?;
            return Ok(());
        }
        if matches!(
            m.method.to_string().as_str(),
            "sort_by" | "sort_by_key" | "sort_unstable_by" | "sort_unstable_by_key"
        ) {
            return self.custom_sort(m);
        }
        if self.io_statement(m)? {
            return Ok(());
        }
        if let Expr::Index(row) = &*m.receiver {
            if m.method == "push" && m.args.len() == 1 {
                return self.push_neighbor(row, &m.args[0]);
            }
        }
        let s = m.span();
        let name = ident(&m.receiver)?;
        if matches!(self.variable(&name, s)?.value, Value::Text(_)) {
            return self.append_text(name, m);
        }
        let shape = &self.variable(&name, s)?.shape;
        if matches!(shape, Shape::TupleVec(_) | Shape::Pairs | Shape::Tuples)
            && matches!(m.method.to_string().as_str(), "sort" | "sort_unstable")
            && m.args.is_empty()
        {
            return self.custom_sort(m);
        }
        if m.method == "insert"
            && m.args.len() == 2
            && matches!(
                shape,
                Shape::Plain | Shape::Chars | Shape::Reference | Shape::Bools
            )
        {
            return self.vec_insert(&name, m);
        }
        if matches!(m.method.to_string().as_str(), "sort" | "sort_unstable")
            && m.args.is_empty()
            && self.segment_name(&m.receiver).is_some()
        {
            return self.sort_rows(&name, s);
        }
        if m.method == "push" && m.args.len() == 1 && matches!(shape, Shape::Segments(..)) {
            let hint = self.element_hint(&name, &m.args[0]);
            let (v, k) = self.initializer_with_hint(&m.args[0], hint.as_deref())?;
            let Value::Array(row) = v else {
                return Err(err(s, "配列の行が必要です"));
            };
            return self.append_row(&name, row, k, &m.args[0], s);
        }
        let tuple_push = m.method == "push"
            && m.args.len() == 1
            && matches!(
                shape,
                Shape::TupleVec(_) | Shape::Plain | Shape::Chars | Shape::Bools
            );
        if matches!(shape, Shape::Plain | Shape::Reference | Shape::Chars)
            && m.args.is_empty()
            && matches!(
                m.method.to_string().as_str(),
                "reverse" | "sort" | "sort_unstable" | "dedup"
            )
        {
            let var = self.writable(&name, s)?;
            if m.method == "dedup" && var.fixed {
                return Err(err(s, "dedup は Vec 専用です"));
            }
            let Value::Array(data) = &var.value else {
                return Err(err(s, "一次元配列が必要です"));
            };
            // Map each destination to its original index. Rotate cycles by swaps
            // to preserve cell origins and reverse playback.
            let mut order: Vec<_> = (0..data.len()).collect();
            let mut keep = data.len();
            if m.method == "dedup" {
                // Move adjacent repeats to the end, retaining the first writer.
                let duplicate = |i: usize| i > 0 && data[i] == data[i - 1];
                keep = order.iter().filter(|&&i| !duplicate(i)).count();
                order.sort_by_key(|&i| duplicate(i));
            } else if m.method == "reverse" {
                order.reverse();
            } else {
                order.sort_by_key(|&i| data[i]);
            }
            for i in 0..order.len() {
                let mut left = i;
                while order[left] != i {
                    let right = std::mem::replace(&mut order[left], left);
                    let Value::Array(a) = &mut self.writable(&name, s)?.value else {
                        unreachable!()
                    };
                    a.swap(left, right);
                    self.emit(
                        s,
                        Action::ArraySwap {
                            name: name.clone(),
                            left,
                            right,
                        },
                    )?;
                    left = right;
                }
                order[left] = left;
            }
            for index in (keep..order.len()).rev() {
                let Value::Array(a) = &mut self.writable(&name, s)?.value else {
                    unreachable!()
                };
                a.pop();
                self.emit(
                    s,
                    Action::ArrayWrite {
                        name: name.clone(),
                        index,
                        value: None,
                    },
                )?;
            }
            return Ok(());
        }
        if matches!(shape, Shape::TupleVec(_) | Shape::Chars) && m.method == "remove" {
            self.remove(m)?;
            return Ok(());
        }
        let typed_op = matches!(shape, Shape::Chars | Shape::Bools) && m.method == "swap"
            || *shape == Shape::Chars && m.method == "pop";
        if !matches!(shape, Shape::Plain | Shape::Reference) && !typed_op && !tuple_push {
            self.container_method(m, false)?;
            return Ok(());
        }
        if m.method == "remove" {
            self.remove(m)?;
            return Ok(());
        }
        let mut params = vec![];
        for arg in &m.args {
            if tuple_push {
                let hint = self.element_hint(&name, arg);
                let (v, kind) = self.initializer_with_hint(arg, hint.as_deref())?;
                if let (Value::Array(row), Shape::Tuple(_)) = (&v, &kind) {
                    return self.push_tuple(name, row.clone(), false, s);
                }
                if matches!(kind, Shape::Segments(..)) || matches!(v, Value::Matrix { .. }) {
                    let item = Self::nested_item(v, kind, s)?;
                    return self.start_composite(&name, Form::Vector, vec![item], s);
                }
                if let Value::Array(row) = v {
                    if matches!(
                        kind,
                        Shape::Plain | Shape::Chars | Shape::Bools | Shape::Reference
                    ) {
                        return self.append_row(&name, row, kind, arg, s);
                    }
                    let item = composite::normalize_item(Value::Array(row), &kind);
                    if matches!(item, Value::Composite(_)) {
                        return self.start_composite(&name, Form::Vector, vec![item], s);
                    }
                    return Err(err(s, "行の型に対応していません"));
                }
                if matches!(
                    v,
                    Value::Composite(_) | Value::Text(_) | Value::Optional(_) | Value::Float(_)
                ) && self.variable(&name, s)?.shape == Shape::Plain
                {
                    return self.start_composite(&name, Form::Vector, vec![v], s);
                }
                if matches!(v, Value::Character(_) | Value::Bool(_)) {
                    let (item_shape, cell) = match v {
                        Value::Character(ch) => (Shape::Chars, ch as i128),
                        Value::Bool(b) => (Shape::Bools, i128::from(b)),
                        _ => unreachable!(),
                    };
                    let var = self.writable(&name, s)?;
                    if var.fixed
                        || !(var.shape == item_shape
                            || var.shape == Shape::Plain
                                && matches!(&var.value,Value::Array(a) if a.is_empty()))
                    {
                        return Err(err(s, "Vec の要素型を確認してください"));
                    }
                    var.shape = item_shape;
                    params.push(cell);
                    continue;
                }
                if self.variable(&name, s)?.shape != Shape::Plain {
                    return Err(err(s, "整数タプルが必要です"));
                }
                params.push(int(v, s)?);
            } else {
                if m.method == "push" {
                    let hint = self.element_hint(&name, arg);
                    params.push(int(self.eval_with_hint(arg, hint.as_deref())?, s)?);
                } else {
                    params.push(self.integer(arg)?);
                }
            }
        }
        let limit = self.array_limit();
        let var = self.writable(&name, s)?;
        let Value::Array(a) = &mut var.value else {
            return Err(err(s, "配列が必要です"));
        };
        let action = match (m.method.to_string().as_str(), params.as_slice()) {
            ("swap", [l, r]) => {
                let (left, right) = (*l as usize, *r as usize);
                if left >= a.len() || right >= a.len() {
                    return Err(err(s, "交換位置が配列の範囲外です"));
                }
                a.swap(left, right);
                Action::ArraySwap { name, left, right }
            }
            ("push", [v]) if !var.fixed => {
                if a.len() >= limit {
                    return Err(err(s, format!("配列は {limit} 要素までです")));
                }
                a.push(*v);
                Action::ArrayWrite {
                    name,
                    index: a.len() - 1,
                    value: Some(*v),
                }
            }
            ("pop", []) if !var.fixed => {
                if a.pop().is_none() {
                    return Ok(());
                }
                Action::ArrayWrite {
                    name,
                    index: a.len(),
                    value: None,
                }
            }
            _ => {
                return Err(err(
                    s,
                    "未対応のメソッドまたは引数です。push / pop は Vec 専用です",
                ))
            }
        };
        self.emit(s, action)
    }
    fn print(&mut self, m: &syn::Macro) -> Result<()> {
        let text = self.format_text(m)?;
        self.emit_event(
            m.span(),
            Action::Output { text },
            None,
            m.path.is_ident("print"),
        )
    }

    pub(super) fn format_text(&mut self, m: &syn::Macro) -> Result<String> {
        let params = args(m)?;
        let building = m.path.is_ident("format");
        let limit = if !building && self.profile.is_some() {
            1024 * 1024
        } else {
            MAX_SOURCE
        };
        if building && params.is_empty() {
            return Err(err(m.span(), "format! には書式文字列が必要です"));
        }
        let mut iter = params.iter();
        let mut text = String::new();
        if let Some(expr) = iter.next() {
            let Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(fmt),
                ..
            }) = expr
            else {
                return Err(err(expr.span(), "書式マクロの先頭に書式文字列が必要です"));
            };
            let format = fmt.value();
            let mut rest = format.as_str();
            while let Some(i) = rest.find(['{', '}']) {
                text.push_str(&rest[..i]);
                rest = &rest[i..];
                if rest.starts_with("{{") || rest.starts_with("}}") {
                    text.push(rest.as_bytes()[0] as char);
                    rest = &rest[2..];
                    continue;
                }
                let (field, suffix) = rest
                    .strip_prefix('{')
                    .and_then(|r| r.split_once('}'))
                    .ok_or_else(|| err(m.span(), "書式文字列の波括弧が対応していません"))?;
                rest = suffix;
                let (key, spec) = field.split_once(':').unwrap_or((field, ""));
                let (spec, radix) = if let Some(prefix) = spec.strip_suffix('b') {
                    (prefix, 2)
                } else if let Some(prefix) = spec.strip_suffix('o') {
                    (prefix, 8)
                } else {
                    (spec, 10)
                };
                let (spec, align) = if let Some(w) = spec.strip_prefix("0>") {
                    (w, true)
                } else {
                    (spec, false)
                };
                let width = match spec {
                    "" | "?" if !align => 0,
                    _ if spec.starts_with('.') && radix == 10 && !align => 0,
                    _ if spec.starts_with('0') || align => spec
                        .parse::<usize>()
                        .ok()
                        .filter(|n| *n <= 1024)
                        .ok_or_else(|| err(m.span(), "ゼロ埋めの幅は 1024 以下です"))?,
                    _ => return Err(err(m.span(), format!("未対応の書式です: {field}"))),
                };
                let captured;
                let arg = if key.is_empty() {
                    iter.next()
                        .ok_or_else(|| err(m.span(), "書式マクロの引数が不足しています"))?
                } else {
                    let mut id = syn::parse_str::<syn::Ident>(key).map_err(|_| {
                        err(
                            m.span(),
                            "未対応の書式です。{}、{:?}、{変数名} を使用してください",
                        )
                    })?;
                    id.set_span(fmt.span());
                    captured = Expr::Path(syn::ExprPath {
                        attrs: vec![],
                        qself: None,
                        path: id.into(),
                    });
                    &captured
                };
                let (value, shape) = self.eval_shaped(arg)?;
                if radix != 10 && !matches!(value, Value::Int(_)) {
                    return Err(err(arg.span(), "基数指定には整数が必要です"));
                }
                let digits = if align { 0 } else { width };
                let rendered = match value {
                    Value::Composite(c) => c.display(),
                    Value::Text(t) if spec == "?" => format!("{t:?}"),
                    Value::Character(c) if spec == "?" => format!("{c:?}"),
                    Value::Text(t) => t,
                    Value::Character(c) => c.to_string(),
                    Value::Int(i) if radix != 10 => {
                        let n = self.number_type(arg).map_or_else(
                            || {
                                if i < 0 {
                                    (i as i32 as u32) as u128
                                } else {
                                    i as u128
                                }
                            },
                            |ty| ty.mask(i),
                        );
                        if radix == 2 {
                            format!("{n:0digits$b}")
                        } else {
                            format!("{n:0digits$o}")
                        }
                    }
                    Value::Int(i) => format!("{i:0digits$}"),
                    Value::Float(x) => {
                        if let Some(p) = spec.strip_prefix('.') {
                            let digits = p
                                .parse::<usize>()
                                .ok()
                                .filter(|&n| n <= 1024)
                                .ok_or_else(|| err(m.span(), "小数桁数は 1024 以下です"))?;
                            format!("{x:.digits$}")
                        } else if spec == "?" {
                            format!("{x:?}")
                        } else {
                            x.to_string()
                        }
                    }
                    Value::Bool(b) => b.to_string(),
                    Value::SomeTuple(row) => algovision_trace::some_tuple_label(&row),
                    Value::Optional(Some(x)) if shape.bool_option() => format!("Some({})", x != 0),
                    Value::Optional(Some(x)) if shape.char_option() => {
                        let Value::Character(ch) = eval::character(x, m.span())? else {
                            unreachable!()
                        };
                        format!("Some({ch:?})")
                    }
                    Value::CharOptional(v) => format!("{v:?}"),
                    Value::Optional(v) => format!("{v:?}"),
                    Value::Outcome(v) => format!("{v:?}"),
                    Value::Array(a) if matches!(shape, Shape::OrderedSet(_)) => {
                        let Shape::OrderedSet(w) = shape else {
                            unreachable!()
                        };
                        let rows = a
                            .chunks(w.max(1))
                            .map(|r| {
                                if w == 1 {
                                    r[0].to_string()
                                } else {
                                    tuple_text(r)
                                }
                            })
                            .collect::<Vec<_>>();
                        format!("{{{}}}", rows.join(", "))
                    }
                    Value::Array(a) if shape == Shape::Bools => {
                        format!("{:?}", a.iter().map(|x| *x != 0).collect::<Vec<_>>())
                    }
                    Value::Matrix { data, cols } if shape == Shape::Bools => format!(
                        "{:?}",
                        data.chunks(cols)
                            .map(|row| row.iter().map(|x| *x != 0).collect::<Vec<_>>())
                            .collect::<Vec<_>>()
                    ),
                    Value::Array(a) if shape.tuple_width().is_some() => format!(
                        "[{}]",
                        a.chunks(shape.tuple_width().unwrap_or(1))
                            .map(tuple_text)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Value::Array(a) if matches!(shape, Shape::Tuple(_) | Shape::RefTuple(_)) => {
                        tuple_text(&a)
                    }
                    Value::Array(a) => {
                        Self::segment_debug(&shape, &a).unwrap_or_else(|| format!("{a:?}"))
                    }
                    Value::Matrix { data, cols: 2 } if shape == Shape::Pairs => {
                        format!(
                            "{:?}",
                            data.as_chunks::<2>()
                                .0
                                .iter()
                                .map(|p| (p[0], p[1]))
                                .collect::<Vec<_>>()
                        )
                    }
                    Value::Matrix { data, cols } if shape == Shape::Tuples => {
                        let rows = data
                            .chunks(cols)
                            .map(|row| {
                                format!(
                                    "({}{})",
                                    row.iter()
                                        .map(i128::to_string)
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                    if cols == 1 { "," } else { "" }
                                )
                            })
                            .collect::<Vec<_>>();
                        format!("[{}]", rows.join(", "))
                    }
                    Value::Matrix { data, cols } if matches!(shape, Shape::Cube(..)) => {
                        let Shape::Cube(_, w, flags) = shape else {
                            unreachable!()
                        };
                        if flags {
                            let b: Vec<_> = data.iter().map(|x| *x != 0).collect();
                            format!(
                                "{:?}",
                                b.chunks(cols)
                                    .map(|a| a.chunks(w).collect::<Vec<_>>())
                                    .collect::<Vec<_>>()
                            )
                        } else {
                            format!(
                                "{:?}",
                                data.chunks(cols)
                                    .map(|a| a.chunks(w).collect::<Vec<_>>())
                                    .collect::<Vec<_>>()
                            )
                        }
                    }
                    Value::Matrix { data, cols } if shape == Shape::Chars => {
                        let rows = data
                            .chunks(cols)
                            .map(|row| segments::text(row).chars().collect::<Vec<_>>())
                            .collect::<Vec<_>>();
                        format!("{rows:?}")
                    }
                    Value::Matrix { data, cols } => {
                        format!("{:?}", data.chunks(cols).collect::<Vec<_>>())
                    }
                };
                if align {
                    text.push_str(&format!("{rendered:0>width$}"));
                } else {
                    text.push_str(&rendered);
                }
                if text.len() > limit {
                    return Err(err(m.span(), "出力が長すぎます"));
                }
            }
            text.push_str(rest);
            if iter.next().is_some() {
                return Err(err(m.span(), "書式マクロの引数が多すぎます"));
            }
        }
        if text.len() > limit {
            return Err(err(m.span(), "出力が長すぎます"));
        }
        Ok(text)
    }
}

fn tuple_text(row: &[i128]) -> String {
    format!(
        "({})",
        row.iter()
            .map(i128::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

// Resolve same-block constants before looking up names in enclosing scopes.
fn local_constants(stmts: &[Stmt]) -> Result<Vec<&syn::ItemConst>> {
    use syn::visit::Visit;
    let constants: Vec<_> = stmts
        .iter()
        .filter_map(|s| {
            if let Stmt::Item(syn::Item::Const(c)) = s {
                Some(c)
            } else {
                None
            }
        })
        .collect();
    if constants.is_empty() {
        return Ok(constants);
    }
    let ids: HashMap<_, _> = constants
        .iter()
        .enumerate()
        .map(|(i, c)| (c.ident.to_string(), i))
        .collect();
    if ids.len() != constants.len() {
        return Err(err(constants[0].span(), "定数名が重複しています"));
    }
    struct Uses<'a>(&'a HashMap<String, usize>, Vec<usize>);
    impl Visit<'_> for Uses<'_> {
        fn visit_expr_path(&mut self, p: &syn::ExprPath) {
            if let Some(i) = p.path.get_ident().and_then(|n| self.0.get(&n.to_string())) {
                self.1.push(*i)
            }
        }
    }
    let mut pending = vec![0; constants.len()];
    let mut dependents = vec![Vec::new(); constants.len()];
    let mut ready = Vec::new();
    for (i, c) in constants.iter().enumerate() {
        let mut deps = Uses(&ids, vec![]);
        deps.visit_expr(&c.expr);
        pending[i] = deps.1.len();
        if pending[i] == 0 {
            ready.push(i)
        }
        for d in deps.1 {
            dependents[d].push(i);
        }
    }
    let mut order = Vec::new();
    while let Some(i) = ready.pop() {
        order.push(constants[i]);
        for &j in &dependents[i] {
            pending[j] -= 1;
            if pending[j] == 0 {
                ready.push(j)
            }
        }
    }
    if order.len() != constants.len() {
        return Err(err(constants[0].span(), "定数の循環参照です"));
    }
    Ok(order)
}
