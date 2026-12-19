//! Block-local, non-escaping closures with read-only lexical captures.
use super::*;
use syn::visit::Visit;

pub(super) struct LocalClosure {
    pub(super) expr: syn::ExprClosure,
    integer_types: HashMap<String, scalars::IntType>,
    error_types: HashMap<String, scalars::IntType>,
    tuple_types: HashMap<String, Vec<Option<scalars::IntType>>>,
    closures: HashMap<String, std::rc::Rc<LocalClosure>>,
    captured: Vec<(String, Variable, Inputs)>,
}

#[derive(Default)]
struct Names(
    std::collections::BTreeSet<String>,
    std::collections::HashSet<String>,
);
impl Names {
    fn record(&mut self, n: String) {
        if !self.1.contains(&n) {
            self.0.insert(n);
        }
    }
    fn bind(&mut self, p: &Pat) {
        match p {
            Pat::Ident(i) => {
                self.1.insert(i.ident.to_string());
            }
            Pat::Reference(r) => self.bind(&r.pat),
            Pat::Type(t) => self.bind(&t.pat),
            Pat::Tuple(t) => {
                for p in &t.elems {
                    self.bind(p)
                }
            }
            Pat::TupleStruct(t) => {
                for p in &t.elems {
                    self.bind(p)
                }
            }
            _ => (),
        }
    }
}
impl Visit<'_> for Names {
    fn visit_block(&mut self, b: &syn::Block) {
        let saved = self.1.clone();
        for stmt in &b.stmts {
            if let syn::Stmt::Item(syn::Item::Fn(f)) = stmt {
                self.1.insert(f.sig.ident.to_string());
            }
        }
        for stmt in &b.stmts {
            if let syn::Stmt::Local(l) = stmt {
                if let Some(init) = &l.init {
                    self.visit_expr(&init.expr);
                }
                self.bind(&l.pat);
            } else {
                self.visit_stmt(stmt);
            }
        }
        self.1 = saved;
    }
    fn visit_expr_for_loop(&mut self, e: &syn::ExprForLoop) {
        self.visit_expr(&e.expr);
        let saved = self.1.clone();
        self.bind(&e.pat);
        self.visit_block(&e.body);
        self.1 = saved;
    }
    fn visit_arm(&mut self, a: &syn::Arm) {
        let saved = self.1.clone();
        self.bind(&a.pat);
        if let Some((_, guard)) = &a.guard {
            self.visit_expr(guard)
        }
        self.visit_expr(&a.body);
        self.1 = saved;
    }
    fn visit_expr_closure(&mut self, c: &syn::ExprClosure) {
        let saved = self.1.clone();
        for pat in &c.inputs {
            self.bind(pat);
        }
        self.visit_expr(&c.body);
        self.1 = saved;
    }
    fn visit_item_fn(&mut self, _: &syn::ItemFn) {}
    fn visit_expr_path(&mut self, e: &syn::ExprPath) {
        if let Some(n) = e.path.get_ident() {
            self.record(n.to_string());
        }
    }
    fn visit_macro(&mut self, m: &syn::Macro) {
        if m.path.is_ident("vec") {
            let mut group =
                proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.tokens.clone());
            group.set_span(m.span());
            if let Ok(array) = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(group).into()) {
                self.visit_expr(&array);
            }
            return;
        }
        let Ok(args) = eval::args(m) else { return };
        if ["format", "println", "print"]
            .iter()
            .any(|n| m.path.is_ident(n))
        {
            if let Some(Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(fmt),
                ..
            })) = args.first()
            {
                let text = fmt.value();
                let mut rest = text.as_str();
                while let Some(i) = rest.find(['{', '}']) {
                    rest = &rest[i..];
                    if rest.starts_with("{{") || rest.starts_with("}}") {
                        rest = &rest[2..];
                        continue;
                    }
                    let Some((field, suffix)) =
                        rest.strip_prefix('{').and_then(|r| r.split_once('}'))
                    else {
                        break;
                    };
                    let key = field.split_once(':').map_or(field, |p| p.0);
                    if !key.is_empty() {
                        self.record(key.to_owned())
                    }
                    rest = suffix;
                }
            }
        }
        for arg in &args {
            self.visit_expr(arg);
        }
    }
}
impl Machine<'_> {
    pub(super) fn bind_closure(&mut self, pat: &Pat, expr: &syn::ExprClosure) -> Result<()> {
        let (name, _) = binding(pat)?;
        if expr.asyncness.is_some() || expr.capture.is_some() {
            return Err(err(expr.span(), "async / move クロージャは未対応です"));
        }
        let mut names = Names::default();
        names.visit_expr(&expr.body);
        for p in &expr.inputs {
            names.0.remove(&binding(p)?.0);
        }
        let mut captured = Vec::new();
        let mut integer_types = HashMap::new();
        let mut error_types = HashMap::new();
        let mut tuple_types = HashMap::new();
        let mut closures = HashMap::new();
        for n in names.0 {
            if let Some(f) = self.callable_owner(&n, expr.span()) {
                if let Some(closure) = f.closures.get(&n) {
                    closures.insert(n, closure.clone());
                    continue;
                }
                if let Some(ty) = f.integer_types.get(&n) {
                    integer_types.insert(n.clone(), *ty);
                }
                if let Some(ty) = f.error_types.get(&n) {
                    error_types.insert(n.clone(), *ty);
                }
                if let Some(fields) = f.tuple_types.get(&n) {
                    tuple_types.insert(n.clone(), fields.clone());
                }
                let mut v = self.variable(&n, expr.span())?.clone();
                self.note(&n, None);
                if matches!(v.value, Value::Array(_) | Value::Matrix { .. }) {
                    self.capture_row(&n);
                }
                let origins = std::mem::take(&mut self.pending);
                self.budget = self
                    .budget
                    .checked_sub(calls::cost(&v.value) + flow::input_cost(&origins))
                    .ok_or_else(|| err(expr.span(), "クロージャの保存上限です"))?;
                v.mutable = false;
                captured.push((n, v, origins));
            }
        }
        self.clear_binding(&name, pat.span())?;
        let f = self.frames.last_mut().unwrap();
        f.binding_positions
            .insert(name.clone(), pat.span().byte_range().start);
        f.closures.insert(
            name,
            std::rc::Rc::new(LocalClosure {
                expr: expr.clone(),
                captured,
                integer_types,
                error_types,
                tuple_types,
                closures,
            }),
        );
        Ok(())
    }

    fn closure_argument(
        &mut self,
        shape: &Shape,
        value: &Value,
        direct_binding: bool,
        s: Span,
    ) -> Result<algovision_trace::Argument> {
        let data = std::mem::take(&mut self.pending);
        let row_offsets = if let Shape::Segments(_, offsets) = shape {
            Some(offsets.clone())
        } else {
            None
        };
        let cost = flow::input_cost(&data) + row_offsets.as_ref().map_or(0, |v| v.len() * 8);
        self.budget = self
            .budget
            .checked_sub(cost)
            .ok_or_else(|| err(s, "引数の記録上限です"))?;
        Ok(algovision_trace::Argument {
            kind: shape
                .hint(&self.records, value)
                .and_then(|h| h.fields.get("kind").cloned()),
            row_offsets,
            direct_binding,
            inputs: data.inputs,
            cells: data.cells,
            partial: data.partial,
            moved: data.moved,
            borrow: None,
        })
    }
    pub(super) fn call_closure(
        &mut self,
        function: String,
        closure: std::rc::Rc<LocalClosure>,
        call: &syn::ExprCall,
    ) -> Result<Option<(Value, Shape)>> {
        let expr = &closure.expr;
        let s = call.span();
        if expr.inputs.len() != call.args.len() {
            return Err(err(s, "クロージャの引数の数が異なります"));
        }
        if self.calls.len() >= calls::MAX_DEPTH {
            return Err(err(s, "呼び出し深度の上限です"));
        }
        let outer = std::mem::take(&mut self.pending);
        let mut frame = Frame {
            closures: closure.closures.clone(),
            integer_types: closure.integer_types.clone(),
            error_types: closure.error_types.clone(),
            tuple_types: closure.tuple_types.clone(),
            ..Default::default()
        };
        if let syn::ReturnType::Type(_, ty) = &expr.output {
            frame.return_type = scalars::declared_integer(ty);
            frame.return_error = scalars::error_hint(ty);
            frame.return_tuple = scalars::tuple_annotation(ty);
        }
        for n in closure.closures.keys() {
            frame
                .binding_positions
                .insert(n.clone(), expr.span().byte_range().start);
        }
        let mut args = Vec::new();
        let mut sources = Vec::new();
        let mut available = self.budget;
        for (p, a) in expr.inputs.iter().zip(&call.args) {
            let (name, mutable) = binding(p)?;
            let declared = if let Pat::Type(t) = p {
                Some(&*t.ty)
            } else {
                None
            };
            let hint = declared.and_then(scalars::binding_hint);
            let fields = declared.and_then(scalars::tuple_annotation);
            let (value, shape) = if let Some(types) = &fields {
                self.local_tuple(a, Some(types))?
            } else {
                self.typed_initializer(a, hint.as_deref(), declared.and_then(scalars::error_hint))?
            };
            if let Some(ty) = declared
                .and_then(scalars::declared_integer)
                .or_else(|| self.number_type(a))
            {
                frame.integer_types.insert(name.clone(), ty);
            }
            if let Some(ty) = declared
                .and_then(scalars::error_hint)
                .or_else(|| self.error_type(a))
            {
                frame.error_types.insert(name.clone(), ty);
            }
            if let Some(fields) = fields.or_else(|| self.tuple_widths(a)) {
                frame.tuple_types.insert(name.clone(), fields);
            }
            let (value, shape) = if let Pat::Type(t) = p {
                calls::checked(calls::kind(&t.ty)?, value, &shape, a.span())?
            } else {
                (value, shape)
            };
            available = available
                .checked_sub(calls::cost(&value))
                .ok_or_else(|| err(s, "引数の記録上限です"))?;
            if matches!(
                value,
                Value::Array(_) | Value::Matrix { .. } | Value::Text(_) | Value::Composite(_)
            ) && !matches!(
                shape,
                Shape::Tuple(_)
                    | Shape::RefTuple(_)
                    | Shape::Reference
                    | Shape::DoubleRef
                    | Shape::SharedChars
            ) && !shape.borrowed_option()
            {
                self.transfer_argument(a, true)?;
            }
            sources.push(self.closure_argument(
                &shape,
                &value,
                flow::binding_source(a).is_some(),
                s,
            )?);
            args.push((name.clone(), value.clone()));
            frame
                .binding_positions
                .insert(name.clone(), p.span().byte_range().start);
            if frame
                .vars
                .insert(
                    name,
                    Variable {
                        value,
                        shape,
                        mutable,
                        fixed: false,
                    },
                )
                .is_some()
            {
                return Err(err(s, "引数名が重複しています"));
            }
        }
        for (name, v, origins) in &closure.captured {
            self.pending = origins.clone();
            available = available
                .checked_sub(calls::cost(&v.value))
                .ok_or_else(|| err(s, "引数の記録上限です"))?;
            sources.push(self.closure_argument(&v.shape, &v.value, true, s)?);
            args.push((name.clone(), v.value.clone()));
            frame
                .binding_positions
                .insert(name.clone(), expr.span().byte_range().start);
            frame.vars.insert(name.clone(), v.clone());
        }
        let caller_base = std::mem::replace(&mut self.base, self.frames.len());
        self.sequence += 1;
        let id = self.sequence;
        let parent = self.calls.last().copied().unwrap_or(0);
        frame.id = id;
        self.frames.push(frame);
        self.calls.push(id);
        self.emit(
            s,
            Action::FunctionEntered {
                id,
                parent,
                function: function.clone(),
                args,
            },
        )?;
        if let Some(flow) = self.events.last_mut().and_then(|e| e.flow.as_mut()) {
            flow.args = sources;
        }
        let guard = self.guard.take();
        let (end, result) = if let Expr::Block(b) = &*expr.body {
            self.block(&b.block, true)?;
            self.check_control(s)?;
            self.returning
                .take()
                .unwrap_or((b.block.brace_token.span.close(), None))
        } else if matches!(&*expr.body,Expr::Macro(m) if m.mac.path.is_ident("println")||m.mac.path.is_ident("print"))
            || matches!(&*expr.body, Expr::Assign(_))
        {
            self.statement(&expr.body, false)?;
            (expr.body.span(), None)
        } else if let Expr::Call(c) = &*expr.body {
            if ident(&c.func).is_ok_and(|name| {
                self.functions.contains_key(&name)
                    || closure.closures.contains_key(&name)
                    || self.local_functions.resolve(&name, c.span()).is_some()
            }) {
                (expr.body.span(), self.call(c)?)
            } else {
                (expr.body.span(), Some(self.initializer(&expr.body)?))
            }
        } else {
            (expr.body.span(), Some(self.initializer(&expr.body)?))
        };
        let result_type = self.frames[self.base]
            .return_type
            .or_else(|| self.number_type(&expr.body));
        let result = match (&expr.output, result) {
            (syn::ReturnType::Type(_, ty), Some((v, shape))) => {
                Some(calls::checked(calls::kind(ty)?, v, &shape, end)?)
            }
            (syn::ReturnType::Type(_, _), None) => return Err(err(end, "戻り値が必要です")),
            (_, r) => r,
        };
        self.emit(
            end,
            Action::FunctionReturned {
                id,
                function,
                result: result.as_ref().map(|r| r.0.clone()),
            },
        )?;
        self.frames.pop();
        self.calls.pop();
        self.base = caller_base;
        if let Some(ty) = result_type {
            self.frames[self.base]
                .branch_types
                .insert(s.byte_range(), ty);
        }
        self.guard = guard;
        self.pending = outer;
        if result.is_some() {
            self.add_origin(Origin {
                step: self.events.len(),
                ..Default::default()
            });
        }
        Ok(result)
    }
}
