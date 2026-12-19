use super::*;

fn value_arg(p: &Pat) -> Result<(String, bool)> {
    match p {
        Pat::Reference(r) => binding(&r.pat),
        _ => binding(p),
    }
}

impl Machine<'_> {
    // A missing payload must not execute the closure, even to find its result type.
    // Only inspect syntax and binding metadata, never evaluate a receiver or an index.
    fn char_result(&self, expr: &Expr, locals: &HashMap<String, Option<Shape>>) -> Option<Shape> {
        let infer = |e: &Expr| self.char_result(e, locals);
        let tail = |b: &syn::Block| {
            let Some((syn::Stmt::Expr(value, None), prefix)) = b.stmts.split_last() else {
                return None;
            };
            // A let initializer sees the previous binding. The new binding only
            // shadows it for subsequent statements in this branch.
            let mut scope = locals.clone();
            for stmt in prefix {
                if let syn::Stmt::Local(local) = stmt {
                    let init = local.init.as_ref().map(|i| &*i.expr);
                    let mut bindings = Vec::new();
                    self.infer_char_binding(&local.pat, init, &scope, &mut bindings);
                    scope.extend(bindings);
                }
            }
            self.char_result(value, &scope)
        };
        match expr {
            Expr::Lit(l) => matches!(l.lit, syn::Lit::Char(_)).then_some(Shape::CharOption),
            Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                if let Some(ch) = locals.get(&name) {
                    return ch.clone();
                }
                let v = self.variable(&name, expr.span()).ok()?;
                if v.shape.char_option() {
                    Some(v.shape.clone())
                } else {
                    matches!(v.value, Value::Character(_))
                        .then(|| Shape::character_payload(v.shape == Shape::Reference))
                }
            }
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => {
                infer(&u.expr).map(|_| Shape::CharOption)
            }
            Expr::Paren(p) => infer(&p.expr),
            Expr::Block(b) => tail(&b.block),
            Expr::If(b) => tail(&b.then_branch).or_else(|| infer(&b.else_branch.as_ref()?.1)),
            Expr::Cast(c) => matches!(&*c.ty,syn::Type::Path(t) if t.path.is_ident("char"))
                .then_some(Shape::CharOption),
            Expr::Index(i) => ident(&i.expr)
                .is_ok_and(|n| {
                    !locals.contains_key(&n)
                        && self
                            .variable(&n, expr.span())
                            .is_ok_and(|v| v.shape.char_items())
                })
                .then_some(Shape::CharOption),
            Expr::Call(call) => {
                let Ok(name) = ident(&call.func) else {
                    return None;
                };
                if name == "Some" {
                    return call.args.first().and_then(infer);
                }
                self.functions.get(&name).is_some_and(|f|matches!(&f.sig.output,syn::ReturnType::Type(_,t) if matches!(&**t,syn::Type::Path(p) if p.path.is_ident("char")))).then_some(Shape::CharOption)
            }
            Expr::MethodCall(m) if m.method == "nth" => {
                matches!(&*m.receiver,Expr::MethodCall(it) if it.method=="chars")
                    .then_some(Shape::CharOption)
            }
            Expr::MethodCall(m)
                if m.method == "clone"
                    || m.method == "unwrap"
                    || m.method == "unwrap_or"
                    || m.method == "unwrap_or_default" =>
            {
                infer(&m.receiver)
            }
            _ => None,
        }
    }

    fn infer_char_binding(
        &self,
        pat: &Pat,
        init: Option<&Expr>,
        scope: &HashMap<String, Option<Shape>>,
        bindings: &mut Vec<(String, Option<Shape>)>,
    ) {
        match pat {
            Pat::Ident(p) => {
                let ch = init.and_then(|e| self.char_result(e, scope));
                bindings.push((p.ident.to_string(), ch));
            }
            Pat::Type(t) => self.infer_char_binding(&t.pat, init, scope, bindings),
            Pat::Reference(r) => {
                let start = bindings.len();
                self.infer_char_binding(&r.pat, init, scope, bindings);
                for (_, kind) in &mut bindings[start..] {
                    if kind.is_some() {
                        *kind = Some(Shape::CharOption);
                    }
                }
            }
            Pat::Tuple(t) => {
                for (i, p) in t.elems.iter().enumerate() {
                    let field = match init {
                        Some(Expr::Tuple(v)) => v.elems.get(i),
                        _ => None,
                    };
                    self.infer_char_binding(p, field, scope, bindings);
                }
            }
            _ => (),
        }
    }

    fn closure_char_result(&self, c: &syn::ExprClosure, input: Option<Shape>) -> Option<Shape> {
        let mut scope = HashMap::new();
        let (pattern, item) = match &c.inputs[0] {
            Pat::Reference(r) => (&*r.pat, input.map(|_| Shape::CharOption)),
            p => (p, input),
        };
        if let Pat::Ident(p) = pattern {
            scope.insert(p.ident.to_string(), item);
        }
        self.char_result(&c.body, &scope)
    }

    // Accepted closures run synchronously once per selected payload. No escaping values.
    pub(super) fn transform(
        &mut self,
        m: &syn::ExprMethodCall,
        dest: Option<&mut Shape>,
        hint: Option<&str>,
    ) -> Result<Value> {
        let s = m.span();
        let [Expr::Closure(c)] = m.args.iter().collect::<Vec<_>>()[..] else {
            return Err(err(s, "クロージャを一つ指定してください"));
        };
        if c.inputs.len() != 1 || c.asyncness.is_some() || c.capture.is_some() {
            return Err(err(s, "引数 1 個のクロージャを指定してください"));
        }
        let op = m.method.to_string();
        if matches!(op.as_str(), "all" | "any" | "find") {
            let extra::Iteration {
                name,
                indices,
                indexed,
                borrowed,
                row_cells,
            } = self.iteration(&m.receiver, true)?;
            if indexed {
                return Err(err(s, "添字付き反復は未対応です"));
            }
            let compound = self.is_composite(&name, s) && op != "find";
            if !compound
                && !row_cells
                && !matches!(&self.variable(&name, s)?.value, Value::Array(_))
                || self.variable(&name, s)?.shape.tuple_width().is_some()
            {
                return Err(err(s, "一次元配列が必要です"));
            }
            if let (Some(out), "find") = (dest, op.as_str()) {
                *out = match self.variable(&name, s)?.shape {
                    Shape::Chars | Shape::RefCharItems | Shape::Segments(RowKind::Chars, _) => {
                        Shape::character_payload(borrowed)
                    }
                    Shape::Bools | Shape::Segments(RowKind::Bools, _) => {
                        if borrowed {
                            Shape::RefBoolOption
                        } else {
                            Shape::BoolOption
                        }
                    }
                    _ if borrowed => Shape::RefOption,
                    _ => Shape::Plain,
                };
            }
            for i in indices {
                let x = if compound {
                    self.bind_composite_item(&name, i, &c.inputs[0], borrowed, false, s)?;
                    0
                } else {
                    let x = self.iter_read(&name, i, s)?;
                    let value = self.item_value(&name, x, s)?;
                    let ty = self.number_type(&m.receiver);
                    self.closure_item(&c.inputs[0], value, borrowed, op == "find")?;
                    self.item_integer_type(ty);
                    x
                };
                let result = self.eval(&c.body)?;
                self.leave_binding(c.body.span())?;
                let Value::Bool(test) = result else {
                    return Err(err(s, "条件には bool が必要です"));
                };
                self.emit(c.body.span(), Action::ConditionEvaluated { result: test })?;
                if op == "find" && test {
                    return Ok(Value::Optional(Some(x)));
                }
                if op == "all" && !test || op == "any" && test {
                    return Ok(Value::Bool(test));
                }
            }
            return Ok(if op == "find" {
                Value::Optional(None)
            } else {
                Value::Bool(op == "all")
            });
        }
        // map_err changes only the error. The success type still constrains the receiver.
        let error = self.frames[self.base].expected_error;
        let (v, kind) = if op == "map_err" {
            self.frames[self.base].expected_error = None;
            let result = self.eval_shaped_with_hint(&m.receiver, hint);
            self.frames[self.base].expected_error = error;
            result?
        } else {
            self.eval_shaped(&m.receiver)?
        };
        let x = match (&v, op.as_str()) {
            (Value::Optional(Some(x)) | Value::Outcome(Ok(x)), "map" | "and_then")
            | (Value::Outcome(Err(x)), "map_err") => *x,
            (Value::Optional(None), "map" | "and_then") => {
                if let Some(dest) = dest {
                    let input = kind.char_option().then_some(kind);
                    if let Some(result) = self.closure_char_result(c, input) {
                        *dest = result;
                    }
                }
                return Ok(v);
            }
            (Value::Outcome(Err(_)), "map" | "and_then") | (Value::Outcome(Ok(_)), "map_err") => {
                return Ok(v)
            }
            _ => return Err(err(s, "Option / Result の種類を確認してください")),
        };
        let item = match kind {
            Shape::CharOption | Shape::RefCharOption => eval::character(x, s)?,
            Shape::BoolOption | Shape::RefBoolOption => Value::Bool(x != 0),
            _ => Value::Int(x),
        };
        let borrowed = matches!(
            kind,
            Shape::RefOption | Shape::RefCharOption | Shape::RefBoolOption
        );
        let ty = if op == "map_err" {
            self.error_type(&m.receiver)
        } else {
            self.number_type(&m.receiver)
        };
        self.closure_item(&c.inputs[0], item, borrowed, false)?;
        self.item_integer_type(ty);
        let error_hint = error.map(scalars::IntType::name);
        let output_hint = if op == "map_err" {
            error_hint.as_deref()
        } else {
            hint
        };
        let (out, output_kind) = self.eval_shaped_with_hint(&c.body, output_hint)?;
        self.retain_branch_type(m.span(), &c.body);
        self.leave_binding(c.body.span())?;
        if let Some(dest) = dest {
            if op == "and_then" {
                *dest = output_kind;
            } else if matches!(out, Value::Character(_)) {
                *dest = Shape::character_payload(output_kind == Shape::Reference);
            } else if matches!(out, Value::Bool(_)) {
                *dest = Shape::BoolOption;
            }
        }
        match (v, op.as_str(), out) {
            (Value::Optional(_), "map", Value::Character(y)) => {
                Ok(Value::Optional(Some(y as i128)))
            }
            (Value::Optional(_), "map", Value::Bool(y)) => Ok(Value::Optional(Some(i128::from(y)))),
            (Value::Optional(_), "map", Value::Int(y)) => Ok(Value::Optional(Some(y))),
            (Value::Outcome(_), "map", Value::Int(y)) => Ok(Value::Outcome(Ok(y))),
            (Value::Outcome(_), "map_err", Value::Int(y)) => Ok(Value::Outcome(Err(y))),
            (Value::Optional(_), "and_then", y @ Value::Optional(_))
            | (Value::Outcome(_), "and_then", y @ Value::Outcome(_)) => Ok(y),
            _ => Err(err(s, "クロージャの戻り値を確認してください")),
        }
    }
    fn item_integer_type(&mut self, ty: Option<scalars::IntType>) {
        if let Some(ty) = ty {
            let frame = self.frames.last_mut().unwrap();
            for n in frame.vars.keys() {
                frame.integer_types.insert(n.clone(), ty);
            }
        }
    }
    fn bind_composite_item(
        &mut self,
        name: &str,
        i: usize,
        pat: &Pat,
        borrowed: bool,
        predicate: bool,
        s: Span,
    ) -> Result<()> {
        let Value::Composite(c) = &self.variable(name, s)?.value else {
            return Err(err(s, "複合値の配列が必要です"));
        };
        let item = c
            .items
            .get(i)
            .ok_or_else(|| err(s, "反復中に長さが変わりました"))?
            .clone();
        self.note(name, None);
        let (pat, kind) = Self::closure_pattern(pat, borrowed, predicate)?;
        if matches!(pat, Pat::Ident(_)) && kind != Shape::Plain {
            return self.push_shaped_item(pat, item, kind);
        }
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        self.bind_composite(pat, item, kind != Shape::Plain, false)
    }
    fn item_value(&self, name: &str, x: i128, s: Span) -> Result<Value> {
        Ok(match self.variable(name, s)?.shape {
            Shape::Chars | Shape::RefCharItems | Shape::Segments(RowKind::Chars, _) => {
                eval::character(x, s)?
            }
            Shape::Bools | Shape::Segments(RowKind::Bools, _) => Value::Bool(x != 0),
            _ => Value::Int(x),
        })
    }
    fn closure_pattern(mut p: &Pat, borrowed: bool, predicate: bool) -> Result<(&Pat, Shape)> {
        let mut refs = usize::from(borrowed) + usize::from(predicate);
        while let Pat::Reference(r) = p {
            refs = refs
                .checked_sub(1)
                .ok_or_else(|| err(p.span(), "参照の数が合いません"))?;
            p = &r.pat;
        }
        let kind = match refs {
            0 => Shape::Plain,
            1 => Shape::Reference,
            _ => Shape::DoubleRef,
        };
        Ok((p, kind))
    }
    fn closure_item(
        &mut self,
        p: &Pat,
        value: Value,
        borrowed: bool,
        predicate: bool,
    ) -> Result<()> {
        let (p, kind) = Self::closure_pattern(p, borrowed, predicate)?;
        self.push_shaped_item(p, value, kind)
    }
    pub(super) fn push_binding(&mut self, p: &Pat, value: Value) -> Result<()> {
        self.push_item(p, value, false)
    }
    fn push_item(&mut self, p: &Pat, value: Value, borrowed: bool) -> Result<()> {
        let shape = if borrowed && matches!(p, Pat::Ident(_)) {
            Shape::Reference
        } else {
            Shape::Plain
        };
        self.push_shaped_item(p, value, shape)
    }
    pub(super) fn push_shaped_item(&mut self, p: &Pat, value: Value, shape: Shape) -> Result<()> {
        self.sequence += 1;
        self.frames.push(Frame {
            id: self.sequence,
            ..Default::default()
        });
        if matches!(p, Pat::Wild(_)) {
            return Ok(());
        }
        let (name, mutable) = value_arg(p)?;
        self.declare(
            name,
            Variable {
                value,
                mutable,
                fixed: false,
                shape,
            },
            p.span(),
        )
    }
    pub(super) fn leave_binding(&mut self, s: Span) -> Result<()> {
        let frame = self
            .frames
            .pop()
            .ok_or_else(|| err(s, "スコープがありません"))?;
        self.emit(s, Action::ScopeExited)?;
        if let Some(event) = self.events.last_mut() {
            event.scope = frame.id
        }
        Ok(())
    }
    pub(super) fn chars(&mut self, call: &syn::ExprMethodCall) -> Result<String> {
        if call.args.is_empty() {
            if let Value::Text(text) = self.eval(&call.receiver)? {
                return Ok(text);
            }
        }
        Err(err(call.span(), "文字列の chars() が必要です"))
    }
    pub(super) fn character_loop(
        &mut self,
        f: &syn::ExprForLoop,
        m: &syn::ExprMethodCall,
        indexed: bool,
        reverse: bool,
    ) -> Result<()> {
        let mut text = self.chars(m)?;
        if reverse {
            text = text.chars().rev().collect()
        }
        let inputs = self.pending.clone();
        self.emit(f.span(), Action::LoopStarted { depth: 1 })?;
        for (i, ch) in text.chars().enumerate() {
            self.pending = inputs.clone();
            self.emit(f.span(), Action::LoopIteration)?;
            self.scalar_body(f, Value::Character(ch), indexed.then_some(i), false)?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn append_text(&mut self, name: String, m: &syn::ExprMethodCall) -> Result<()> {
        let s = m.span();
        if m.args.len() != 1 {
            return Err(err(s, "push / push_str の引数は 1 個です"));
        }
        let tail = match (m.method.to_string().as_str(), self.eval(&m.args[0])?) {
            ("push", Value::Character(c)) => c.to_string(),
            ("push_str", Value::Text(t)) => t,
            _ => return Err(err(s, "push は char、push_str は文字列が必要です")),
        };
        self.note(&name, None);
        let Value::Text(t) = &mut self.writable(&name, s)?.value else {
            return Err(err(s, "String が必要です"));
        };
        if t.len() + tail.len() > MAX_SOURCE {
            return Err(err(s, "文字列の上限は 32 KiB です"));
        }
        t.push_str(&tail);
        let value = Value::Text(t.clone());
        self.emit(s, Action::VariableChanged { name, value })
    }
    pub(super) fn slice_value(
        &mut self,
        i: &syn::ExprIndex,
        range: &syn::ExprRange,
        shape: Option<&mut Shape>,
    ) -> Result<Value> {
        let s = i.span();
        let name = ident(&i.expr)?;
        let ((lo, end), address) = self.address_inputs(|vm| {
            let lo = range
                .start
                .as_ref()
                .map(|x| vm.index(x))
                .transpose()?
                .unwrap_or(0);
            let end = range.end.as_ref().map(|x| vm.index(x)).transpose()?;
            Ok((lo, end))
        })?;
        let var = self.variable(&name, s)?;
        let len = match (&var.shape, &var.value) {
            (Shape::Segments(_, offsets), _) => offsets.len() - 1,
            (kind, Value::Array(v)) => v.len() / kind.tuple_width().unwrap_or(1),
            (_, Value::Text(t)) => t.len(),
            _ => return Err(err(s, "配列か文字列が必要です")),
        };
        let hi = end
            .unwrap_or(len)
            .checked_add(usize::from(matches!(
                range.limits,
                syn::RangeLimits::Closed(_)
            )))
            .ok_or_else(|| err(s, "スライスの範囲外です"))?;
        if lo > hi || hi > len {
            return Err(err(s, "スライスの範囲外です"));
        }
        if let Value::Text(text) = &var.value {
            let part = text
                .get(lo..hi)
                .ok_or_else(|| err(s, "文字の境界で区切ってください"))?
                .to_owned();
            self.note(&name, None);
            return Ok(Value::Text(part));
        }
        // Ranges use logical row indices. Only the trace reads use flat cells.
        let indices = if let Shape::Segments(kind, offsets) = &var.shape {
            let dest =
                shape.ok_or_else(|| err(s, "行スライスは変数に代入してから使用してください"))?;
            let start = offsets[lo];
            *dest = Shape::Segments(*kind, offsets[lo..=hi].iter().map(|n| n - start).collect());
            start..offsets[hi]
        } else if let Some(width) = var.shape.tuple_width() {
            if let Some(dest) = shape {
                *dest = Shape::TupleVec(width);
            }
            lo * width..hi * width
        } else {
            if matches!(var.shape, Shape::Bools | Shape::Chars) {
                if let Some(dest) = shape {
                    *dest = var.shape.clone();
                }
            }
            lo..hi
        };
        if indices.is_empty() {
            self.note(&name, None);
        }
        let mut data = Vec::new();
        let mut cells = Vec::new();
        for index in indices {
            let v = self.array(&name, s)?[index];
            data.push(v);
            self.emit_with_address(
                s,
                Action::ArrayRead {
                    name: name.clone(),
                    index,
                    value: v,
                },
                Some(address.clone()),
            )?;
            cells.push(vec![Origin {
                step: self.events.len(),
                ..Default::default()
            }])
        }
        self.pending.cells = cells;
        Ok(Value::Array(data))
    }
    // Evaluate supported iterator adaptors in source order, once per input.
    // A closure parameter has a real declaration and scope in the trace.
    pub(super) fn pipeline(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Value> {
        self.pipeline_loop(m, hint, shape, None, None)
    }
    pub(super) fn pipeline_loop(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
        consumer: Option<(&syn::ExprForLoop, bool, &str)>,
        argument: Option<(&Expr, &mut String)>,
    ) -> Result<Value> {
        let s = m.span();
        let mut seen = std::collections::HashSet::new();
        let mut last = None;
        let mut ordinal = 0;
        let combine = if m.method == "fold" || m.method == "reduce" {
            let fold = m.method == "fold";
            if m.args.len() != 1 + usize::from(fold) {
                return Err(err(s, "畳み込みの引数を確認してください"));
            }
            let Some(Expr::Closure(c)) = m.args.last() else {
                return Err(err(s, "畳み込みにはクロージャが必要です"));
            };
            if c.inputs.len() != 2 || c.asyncness.is_some() {
                return Err(err(s, "畳み込みには引数2個が必要です"));
            }
            Some(c)
        } else {
            None
        };
        if combine.is_none() && m.method != "join" && !m.args.is_empty() {
            return Err(err(s, "終端操作の引数が不正です"));
        }
        let mut stages = vec![];
        let mut counts = vec![];
        let mut source = &*m.receiver;
        let mut flat = None;
        if let Expr::MethodCall(stage) = source {
            if stage.method == "flat_map" && stage.args.len() == 1 {
                let Expr::Closure(c) = &stage.args[0] else {
                    return Err(err(s, "flat_map にはクロージャが必要です"));
                };
                if c.inputs.len() != 1 || c.asyncness.is_some() {
                    return Err(err(s, "flat_map には引数1個が必要です"));
                }
                flat = Some(c);
                source = &stage.receiver;
            }
        }
        while let Expr::MethodCall(stage) = source {
            if (stage.method == "skip" || stage.method == "take") && stage.args.len() == 1 {
                let mut inner = &*stage.receiver;
                while let Expr::MethodCall(adaptor) = inner {
                    if adaptor.method != "skip" && adaptor.method != "take" {
                        break;
                    }
                    inner = &adaptor.receiver;
                }
                let mut root = inner;
                loop {
                    match root {
                        Expr::Paren(p) => root = &p.expr,
                        Expr::MethodCall(c) if c.method == "rev" || c.method == "into_iter" => {
                            root = &c.receiver
                        }
                        _ => break,
                    }
                }
                if matches!(root, Expr::Range(_))
                    || matches!(inner,Expr::MethodCall(c) if matches!(c.method.to_string().as_str(),"map"|"filter"|"filter_map"|"take_while"|"skip_while"))
                {
                    counts.push((stages.len(), &stage.args[0]));
                    stages.push((stage.method.to_string(), None, false, 0));
                    source = &stage.receiver;
                    continue;
                }
            }
            if !matches!(
                stage.method.to_string().as_str(),
                "filter" | "map" | "filter_map" | "take_while" | "skip_while"
            ) {
                break;
            }
            let Some(Expr::Closure(c)) = stage.args.first() else {
                return Err(err(s, "クロージャが必要です"));
            };
            if stage.args.len() != 1 || c.inputs.len() != 1 || c.asyncness.is_some() {
                return Err(err(s, "引数 1 個のクロージャに対応しています"));
            }
            stages.push((stage.method.to_string(), Some(c), false, 0));
            source = &stage.receiver;
        }
        let mut matrix = None;
        if let (Some(c), Expr::MethodCall(it)) = (flat, source) {
            if stages.is_empty()
                && matches!(*it.receiver, Expr::Path(_))
                && (it.method == "iter" || it.method == "into_iter")
                && it.args.is_empty()
            {
                let name = ident(&it.receiver)?;
                if let Value::Matrix { data, .. } = &self.variable(&name, s)?.value {
                    let mut inner = &*c.body;
                    let mut borrowed = it.method == "iter";
                    let mut copied = false;
                    while let Expr::MethodCall(call) = inner {
                        if !call.args.is_empty()
                            || !matches!(
                                call.method.to_string().as_str(),
                                "iter" | "copied" | "cloned" | "into_iter"
                            )
                        {
                            return Err(err(s, "行を平坦化する式が必要です"));
                        }
                        borrowed |= call.method == "iter";
                        copied |= call.method == "copied" || call.method == "cloned";
                        inner = &call.receiver;
                    }
                    if ident(inner)? != value_arg(&c.inputs[0])?.0 {
                        return Err(err(s, "flat_map の行を指定してください"));
                    }
                    matrix = Some((
                        name,
                        (0..data.len()).collect::<Vec<_>>(),
                        borrowed && !copied,
                    ));
                    flat = None;
                }
            }
        }
        let mut flatten = source;
        let mut copied = false;
        if let Expr::MethodCall(c) = flatten {
            if (c.method == "copied" || c.method == "cloned") && c.args.is_empty() {
                copied = true;
                flatten = &c.receiver
            }
        }
        if let Expr::MethodCall(c) = flatten {
            if c.method == "flatten" && c.args.is_empty() {
                let Expr::MethodCall(it) = &*c.receiver else {
                    return Err(err(s, "iter または into_iter が必要です"));
                };
                if !matches!(it.method.to_string().as_str(), "iter" | "into_iter")
                    || !it.args.is_empty()
                {
                    return Err(err(s, "行列の反復が必要です"));
                }
                let name = ident(&it.receiver)?;
                let len = match &self.variable(&name, s)? {
                    Variable {
                        value: Value::Matrix { data, .. },
                        shape: Shape::Plain,
                        ..
                    } => data.len(),
                    Variable {
                        value: Value::Array(a),
                        shape: Shape::Segments(RowKind::Numbers, _),
                        ..
                    } => a.len(),
                    _ => return Err(err(s, "flatten は整数の行列に対応しています")),
                };
                matrix = Some((name, (0..len).collect(), it.method == "iter" && !copied));
            }
        }
        let mut char_source = false;
        let mut sequence = source;
        let mut reverse = false;
        if let Expr::MethodCall(r) = source {
            if r.method == "rev" && r.args.is_empty() {
                sequence = &r.receiver;
                reverse = true
            }
        }
        let mut range = if matches!(sequence,Expr::MethodCall(c) if c.method=="chars"&&c.args.is_empty())
        {
            let Expr::MethodCall(c) = sequence else {
                unreachable!()
            };
            char_source = true;
            let mut data: Vec<_> = self.chars(c)?.chars().map(|x| x as i128).collect();
            if data.len() > self.array_limit() {
                return Err(err(s, "文字列の反復上限を超えました"));
            }
            if reverse {
                data.reverse()
            }
            let it: Box<dyn Iterator<Item = i128>> = Box::new(data.into_iter());
            Some((it, self.pending.clone()))
        } else if let Some(it) = self.integer_range(source)? {
            Some((it, self.pending.clone()))
        } else {
            None
        };
        let flatten_rows = matrix.is_some();
        let pairs = self.pairs(source)?;
        let mut row_cells = false;
        let (name, indices, source_borrowed) = if let Some(p) = &pairs {
            if stages.is_empty() {
                if m.method == "collect" {
                    if let Some(dest) = shape {
                        *dest = Shape::Pairs
                    }
                    return self.pair_collect(p, s);
                }
                return Err(err(s, "ペアを map で整数に変換してください"));
            }
            if stages
                .last()
                .is_some_and(|(op, ..)| op != "map" && op != "filter_map")
            {
                return Err(err(
                    s,
                    "ペアには最初に map または filter_map を使ってください",
                ));
            }
            (String::new(), (0..p.len()).collect(), false)
        } else if range.is_some() {
            (String::new(), Vec::new(), false)
        } else if let Some(rows) = matrix {
            rows
        } else {
            let it = self.iteration(source, true)?;
            if it.indexed && (m.method == "min" || m.method == "max") {
                return Err(err(s, "一次元配列が必要です"));
            }
            row_cells = it.row_cells;
            (it.name, it.indices, it.borrowed)
        };
        for (index, arg) in counts.into_iter().rev() {
            stages[index].3 = self.index(arg)?;
        }
        if let Some((expr, out)) = argument {
            *out = self.text_value(expr)?;
        }
        let separator = if m.method == "join" {
            Some(self.text_value(&m.args[0])?)
        } else {
            None
        };
        let mut joined = String::new();
        let mut first = true;
        // A method receiver (including its adapter arguments) precedes the fold seed.
        let mut acc_type = hint.and_then(scalars::IntType::named);
        let mut acc = if m.method == "fold" {
            let seed = &m.args[0];
            let value = eval::int(self.eval_with_hint(seed, hint)?, seed.span())?;
            acc_type = acc_type.or_else(|| self.number_type(seed));
            Some(value)
        } else {
            None
        };
        let ordinary = range.is_none() && pairs.is_none() && !flatten_rows;
        let compound = ordinary && self.is_composite(&name, s);
        let tuple = ordinary
            && matches!(
                self.variable(&name, s)?.shape,
                Shape::TupleVec(_) | Shape::RefTupleItems(_) | Shape::Pairs | Shape::Tuples
            );
        let chars =
            char_source || row_cells || ordinary && self.variable(&name, s)?.shape.char_items();
        let typed = chars || ordinary && self.variable(&name, s)?.shape == Shape::Bools;
        if tuple && !matches!(stages.last(),Some((op,..)) if op=="map") {
            return Err(err(s, "タプル列には map で変換を指定してください"));
        }
        let converts = stages
            .iter()
            .any(|(op, ..)| matches!(op.as_str(), "map" | "filter_map"));
        let char_terminal =
            chars && matches!(m.method.to_string().as_str(), "min" | "max" | "collect");
        if (compound || typed)
            && !converts
            && (flat.is_some() || (m.method != "count" && !char_terminal))
        {
            return Err(err(s, "整数への変換が必要です"));
        }
        // Infer the output even when take(0), a predicate, or None skips every value.
        let mut borrowed_output = source_borrowed && !converts && flat.is_none();
        let mut char_output = chars.then(|| Shape::character_payload(source_borrowed));
        if chars {
            for (op, closure, ..) in stages.iter().rev() {
                if matches!(op.as_str(), "map" | "filter_map") {
                    if let Some(c) = closure {
                        char_output = self.closure_char_result(c, char_output);
                    }
                }
            }
        }
        if ordinary
            && !tuple
            && !row_cells
            && matches!(self.variable(&name, s)?.value, Value::Matrix { .. })
        {
            return Err(err(s, "行列には flat_map が必要です"));
        }
        let mut data = Vec::new();
        let mut cells = vec![];
        let mut total = 0i128;
        let mut outer = std::mem::take(&mut self.pending);
        let mut stop = false;
        let target = stdio::generic(m)
            .as_deref()
            .and_then(scalars::IntType::named)
            .or_else(|| hint.and_then(scalars::IntType::named))
            .map(scalars::IntType::name);
        let last_map = stages
            .iter()
            .find(|(op, ..)| op == "map" || op == "filter_map")
            .and_then(|(_, c, ..)| *c);
        if let Some((f, _, _)) = consumer {
            self.emit(f.span(), Action::LoopStarted { depth: 1 })?
        }
        let mut indices = indices.into_iter();
        let mut consumed = 0;
        'pipeline: loop {
            if stages
                .iter()
                .any(|(op, _, _, remaining)| op == "take" && *remaining == 0)
            {
                break;
            }
            // Fetch only after checking take(0). Large ranges never allocate an index vector.
            self.pending = Inputs::default();
            let (i, next) = if let Some((values, inputs)) = &mut range {
                let Some(x) = values.next() else {
                    break;
                };
                // A skip stage can discard input without emitting any events.
                if consumed >= self.array_limit() {
                    return Err(err(s, "反復範囲の上限を超えました"));
                }
                consumed += 1;
                self.pending = inputs.clone();
                (0, Some(x))
            } else {
                let Some(i) = indices.next() else {
                    break;
                };
                (i, None)
            };
            let mut pair = pairs
                .as_ref()
                .map(|p| self.pair_read(p, i, s))
                .transpose()?;
            let mut row = if tuple {
                Some(if self.variable(&name, s)?.shape.tuple_width().is_some() {
                    self.sequence_tuple(&name, i, s)?
                } else {
                    self.tuple_row(&name, i, s)?
                })
            } else {
                None
            };
            let mut item_type = self.number_type(source);
            let mut typed_item = typed;
            let mut compound_item = compound;
            let mut x = if let Some(x) = next {
                x
            } else if pair.is_some() || tuple || compound {
                0
            } else if let Value::Matrix { data, .. } = &self.variable(&name, s)?.value {
                let value = data[i];
                self.emit(
                    s,
                    Action::ArrayRead {
                        name: name.clone(),
                        index: i,
                        value,
                    },
                )?;
                value
            } else {
                self.iter_read(&name, i, s)?
            };
            let mut keep = true;
            let mut borrowed = source_borrowed;
            for (op, c, skipped, remaining) in stages.iter_mut().rev() {
                let Some(c) = c else {
                    if *remaining > 0 {
                        *remaining -= 1;
                        if op == "skip" {
                            keep = false;
                            break;
                        }
                    }
                    continue;
                };
                if *skipped {
                    continue;
                }
                let predicate = matches!(op.as_str(), "filter" | "take_while" | "skip_while");
                if compound_item {
                    self.bind_composite_item(&name, i, &c.inputs[0], borrowed, predicate, s)?;
                } else if let Some(values) = pair.take() {
                    self.push_pair(&c.inputs[0], values)?;
                } else if let Some(values) = row.take() {
                    self.bind_elements(&c.inputs[0], &values, true, borrowed)?;
                } else {
                    let value = if typed_item {
                        if char_source {
                            eval::character(x, s)?
                        } else {
                            self.item_value(&name, x, s)?
                        }
                    } else {
                        Value::Int(x)
                    };
                    self.closure_item(&c.inputs[0], value, borrowed, predicate)?;
                    self.item_integer_type(item_type);
                }
                let output_hint = if last_map.is_some_and(|last| std::ptr::eq(last, *c))
                    && matches!(
                        m.method.to_string().as_str(),
                        "collect" | "sum" | "product" | "min" | "max" | "reduce"
                    ) {
                    target.as_deref()
                } else {
                    None
                };
                let (value, result_kind) = if let Expr::Block(b) = &*c.body {
                    let frame = &mut self.frames[self.base];
                    let ret = std::mem::replace(
                        &mut frame.return_type,
                        output_hint.and_then(scalars::IntType::named),
                    );
                    let map_return = std::mem::replace(
                        &mut frame.map_return,
                        matches!(op.as_str(), "map" | "filter_map").then(|| b.span()),
                    );
                    let tuple = frame.return_tuple.take();
                    let error = frame.return_error.take();
                    let guard = self.guard;
                    let parent = self.returning.take();
                    self.block(&b.block, true)?;
                    self.check_control(s)?;
                    let (_, v) = self
                        .returning
                        .take()
                        .ok_or_else(|| err(s, "クロージャに戻り値が必要です"))?;
                    self.returning = parent;
                    self.guard = guard;
                    let frame = &mut self.frames[self.base];
                    frame.return_type = ret;
                    frame.map_return = map_return;
                    frame.return_tuple = tuple;
                    frame.return_error = error;
                    v.ok_or_else(|| err(s, "クロージャに戻り値が必要です"))?
                } else if matches!(op.as_str(), "map" | "filter_map") {
                    let (value, mut kind) = self.eval_shaped_with_hint(&c.body, output_hint)?;
                    self.preserve_mapped_binding(&c.body, &mut kind);
                    (value, kind)
                } else {
                    (self.eval_with_hint(&c.body, output_hint)?, Shape::Plain)
                };
                if op == "map" || op == "filter_map" {
                    item_type = self.number_type(&c.body);
                    // Materializing adapters also need the mapped type after the closure scope exits.
                    if let Some(ty) = item_type {
                        self.frames[self.base]
                            .branch_types
                            .insert(c.span().byte_range(), ty);
                    }
                }
                if last_map.is_some_and(|last| std::ptr::eq(last, *c))
                    && matches!(
                        m.method.to_string().as_str(),
                        "collect" | "sum" | "product" | "min" | "max" | "reduce"
                    )
                {
                    self.retain_branch_type(m.span(), &c.body);
                }
                self.leave_binding(c.body.span())?;
                if let Some(sep) = &separator {
                    if last_map.is_some_and(|last| std::ptr::eq(last, *c)) {
                        if !first {
                            joined.push_str(sep)
                        }
                        first = false;
                        match value {
                            Value::Bool(x) => joined.push_str(if x { "true" } else { "false" }),
                            Value::Float(x) => joined.push_str(&x.to_string()),
                            Value::Character(x) => joined.push(x),
                            Value::Text(x) => joined.push_str(&x),
                            Value::Int(x) => joined.push_str(&x.to_string()),
                            _ => return Err(err(s, "join の対象はスカラーです")),
                        }
                        if joined.len() > MAX_STDIN {
                            return Err(err(s, "連結結果が長すぎます"));
                        }
                        keep = false;
                        break;
                    }
                }
                if op == "map" || op == "filter_map" {
                    compound_item = false;
                    if op == "map" && matches!(value, Value::Character(_)) {
                        typed_item = true;
                        borrowed = result_kind == Shape::Reference;
                    } else {
                        typed_item = result_kind.char_option();
                        borrowed = result_kind == Shape::Reference || result_kind.borrowed_option();
                    }
                }
                if op == "filter_map" {
                    let Value::Optional(item) = value else {
                        return Err(err(s, "filter_map には Option が必要です"));
                    };
                    if let Some(y) = item {
                        x = y;
                    } else {
                        keep = false;
                        break;
                    }
                } else if op != "map" {
                    let Value::Bool(ok) = value else {
                        return Err(err(s, "filter には bool が必要です"));
                    };
                    self.emit(c.body.span(), Action::ConditionEvaluated { result: ok })?;
                    self.add_origin(Origin {
                        step: self.events.len(),
                        ..Default::default()
                    });
                    if op == "skip_while" {
                        if ok {
                            keep = false;
                            break;
                        }
                        *skipped = true;
                        continue;
                    }
                    if !ok {
                        stop = op == "take_while";
                        keep = false;
                        break;
                    }
                } else {
                    x = match value {
                        Value::Character(ch) if chars => ch as i128,
                        value => eval::int(value, s)?,
                    };
                }
            }
            if keep && chars && converts {
                // Prefer the observed type for expressions outside the syntax inference subset.
                char_output = typed_item.then(|| Shape::character_payload(borrowed));
                if typed_item
                    && (flat.is_some()
                        || !matches!(
                            m.method.to_string().as_str(),
                            "collect" | "min" | "max" | "count"
                        ))
                {
                    return Err(err(s, "整数への変換が必要です"));
                }
            }
            let expanded = if let Some(c) = flat.filter(|_| keep) {
                self.push_item(&c.inputs[0], Value::Int(x), borrowed)?;
                self.item_integer_type(item_type);
                borrowed = false;
                let items = match &*c.body {
                    Expr::Range(r) => {
                        let (Some(lo), Some(hi)) = (&r.start, &r.end) else {
                            return Err(err(s, "始点と終点を指定してください"));
                        };
                        let begin = self.integer(lo)?;
                        let end = self.integer(hi)?
                            + i128::from(matches!(r.limits, syn::RangeLimits::Closed(_)));
                        if end - begin > self.array_limit() as i128 {
                            return Err(err(s, "flat_map の要素数が上限を超えました"));
                        }
                        (begin..end).collect()
                    }
                    _ => {
                        let Value::Array(items) = self.eval(&c.body)? else {
                            return Err(err(s, "flat_map には整数配列か範囲を返してください"));
                        };
                        items
                    }
                };
                item_type = self.number_type(&c.body);
                self.leave_binding(c.body.span())?;
                Some(items)
            } else {
                None
            };
            let mut deps = std::mem::take(&mut self.pending);
            if expanded.is_some() {
                deps.cells.clear();
            }
            self.pending = outer;
            self.merge_inputs(&deps);
            outer = std::mem::take(&mut self.pending);
            if stop {
                break;
            }
            if !keep {
                continue;
            }
            for &x in expanded.as_deref().unwrap_or(std::slice::from_ref(&x)) {
                if let Some((f, indexed, mode)) = consumer {
                    if mode == "unique" && !seen.insert(x) || mode == "dedup" && last == Some(x) {
                        continue;
                    }
                    if seen.len() > self.array_limit() {
                        return Err(err(s, "重複除去の上限を超えました"));
                    }
                    last = Some(x);
                    self.pending = deps.clone();
                    self.emit(f.span(), Action::LoopIteration)?;
                    let item = if typed_item && chars {
                        eval::character(x, s)?
                    } else if typed_item {
                        Value::Bool(x != 0)
                    } else {
                        Value::Int(x)
                    };
                    self.typed_value_body(
                        f,
                        item,
                        indexed.then_some(ordinal),
                        borrowed,
                        Shape::Plain,
                        item_type,
                    )?;
                    ordinal += 1;
                    if self.end_iteration() {
                        break 'pipeline;
                    }
                    continue;
                }
                if data.len() >= self.array_limit() {
                    return Err(err(s, "反復結果の要素数が上限を超えました"));
                }
                if let Some(c) = combine {
                    if m.method == "reduce" {
                        acc_type = acc_type.or(item_type);
                        item_type = item_type.or(acc_type);
                    }
                    acc = Some(if let Some(previous) = acc {
                        self.pending = outer;
                        self.push_binding(&c.inputs[0], Value::Int(previous))?;
                        self.item_integer_type(acc_type);
                        self.pending = deps.clone();
                        self.push_item(&c.inputs[1], Value::Int(x), borrowed)?;
                        self.item_integer_type(item_type);
                        let width = acc_type.map(scalars::IntType::name);
                        let result = eval::int(
                            self.eval_with_hint(&c.body, width.as_deref())?,
                            c.body.span(),
                        )?;
                        acc_type = acc_type.or_else(|| self.number_type(&c.body));
                        self.leave_binding(c.body.span())?;
                        self.leave_binding(c.body.span())?;
                        outer = std::mem::take(&mut self.pending);
                        result
                    } else {
                        x
                    });
                }
                if m.method == "sum" {
                    total += x;
                    if !(MIN_INT..=MAX_INT).contains(&total) {
                        return Err(err(s, "合計の範囲超過です"));
                    }
                }
                data.push(x);
                if m.method == "collect" {
                    borrowed_output = borrowed;
                    cells.push(deps.inputs.clone());
                }
            }
        }
        self.pending = outer;
        if separator.is_some() {
            return Ok(Value::Text(joined));
        }
        if let Some(kind) = char_output {
            if m.method == "collect" {
                self.pending.cells = cells;
                return self.finish_characters(data, m, hint, shape, kind.borrowed_option());
            }
            if m.method == "min" || m.method == "max" {
                if let Some(dest) = shape {
                    *dest = kind;
                }
            }
        } else if m.method == "collect" && borrowed_output {
            if let Some(dest) = shape {
                *dest = Shape::RefItems;
            }
        }
        if combine.is_some() {
            if let Some(ty) = acc_type {
                self.frames[self.base]
                    .branch_types
                    .insert(s.byte_range(), ty);
            }
        }
        if m.method == "fold" {
            Ok(Value::Int(acc.unwrap()))
        } else if m.method == "min" {
            Ok(Value::Optional(data.into_iter().min()))
        } else if m.method == "max" {
            Ok(Value::Optional(data.into_iter().max()))
        } else if m.method == "product" {
            data.into_iter()
                .try_fold(1i128, |a, b| {
                    a.checked_mul(b)
                        .filter(|n| (MIN_INT..=MAX_INT).contains(n))
                        .ok_or_else(|| err(s, "積の範囲超過です"))
                })
                .map(Value::Int)
        } else if m.method == "reduce" {
            Ok(Value::Optional(acc))
        } else if m.method == "collect" {
            self.pending.cells = cells;
            Ok(Value::Array(data))
        } else if m.method == "count" {
            Ok(Value::Int(data.len() as i128))
        } else {
            Ok(Value::Int(total))
        }
    }
    pub(super) fn row_field(
        &mut self,
        row: &syn::ExprIndex,
        member: &syn::Member,
    ) -> Result<(String, usize)> {
        let name = ident(&row.expr)?;
        let s = row.span();
        let r = self.index(&row.index)?;
        let var = self.variable(&name, s)?;
        if let (Some(width), syn::Member::Unnamed(k), Value::Array(a)) =
            (var.shape.tuple_width(), member, &var.value)
        {
            if k.index as usize >= width || r >= a.len() / width {
                return Err(err(s, "整数ペアの範囲外です"));
            }
            return Ok((name, r * width + k.index as usize));
        }
        let Value::Matrix { cols, data } = &var.value else {
            return Err(err(s, "構造体またはタプルの配列が必要です"));
        };
        let c = match (&var.shape, member) {
            (Shape::Rows(t), syn::Member::Named(id)) => self.records[t]
                .iter()
                .position(|k| id == k)
                .ok_or_else(|| err(s, "不明なフィールドです"))?,
            (Shape::Plain | Shape::Pairs | Shape::Tuples, syn::Member::Unnamed(k)) => {
                k.index as usize
            }
            _ => return Err(err(s, "不正なフィールドです")),
        };
        if c >= *cols || r >= data.len() / cols {
            return Err(err(s, "タプル配列または構造体配列の範囲外です"));
        }
        Ok((name, r * cols + c))
    }
}
