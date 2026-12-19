//! Block-local, non-escaping closures with read-only lexical captures.
use super::*;
use syn::visit::Visit;

pub(super) struct LocalClosure {
    expr: syn::ExprClosure,
    closures: HashMap<String, std::rc::Rc<LocalClosure>>,
    captured: Vec<(String, Variable)>,
}

#[derive(Default)]
struct Names(std::collections::BTreeSet<String>);
impl Visit<'_> for Names {
    fn visit_expr_path(&mut self, e: &syn::ExprPath) {
        if let Some(n) = e.path.get_ident() {
            self.0.insert(n.to_string());
        }
    }
    fn visit_macro(&mut self, m: &syn::Macro) {
        fn collect(names: &mut Names, tokens: proc_macro2::TokenStream) {
            for token in tokens {
                match token {
                    proc_macro2::TokenTree::Ident(id) => {
                        names.0.insert(id.to_string());
                    }
                    proc_macro2::TokenTree::Literal(lit) => {
                        if let Ok(t) = syn::parse_str::<syn::LitStr>(&lit.to_string()) {
                            for field in t.value().split('{').skip(1) {
                                if let Some(name) = field.split(['}', ':']).next() {
                                    names.0.insert(name.to_owned());
                                }
                            }
                        }
                    }
                    proc_macro2::TokenTree::Group(g) => collect(names, g.stream()),
                    _ => (),
                }
            }
        }
        collect(self, m.tokens.clone())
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
        let mut closures = HashMap::new();
        for n in names.0 {
            if let Some(f) = self.frames[self.base..]
                .iter()
                .rev()
                .find(|f| f.vars.contains_key(&n) || f.closures.contains_key(&n))
            {
                if let Some(closure) = f.closures.get(&n) {
                    closures.insert(n, closure.clone());
                    continue;
                }
                let mut v = self.variable(&n, expr.span())?.clone();
                self.budget = self
                    .budget
                    .checked_sub(calls::cost(&v.value))
                    .ok_or_else(|| err(expr.span(), "クロージャの保存上限です"))?;
                v.mutable = false;
                captured.push((n, v));
            }
        }
        self.clear_binding(&name, pat.span())?;
        let f = self.frames.last_mut().unwrap();
        f.closures.insert(
            name,
            std::rc::Rc::new(LocalClosure {
                expr: expr.clone(),
                captured,
                closures,
            }),
        );
        Ok(())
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
            ..Default::default()
        };
        let mut args = Vec::new();
        let mut available = self.budget;
        for (p, a) in expr.inputs.iter().zip(&call.args) {
            let (name, mutable) = binding(p)?;
            let (value, shape) = self.initializer(a)?;
            let (value, shape) = if let Pat::Type(t) = p {
                calls::checked(calls::kind(&t.ty)?, value, &shape, a.span())?
            } else {
                (value, shape)
            };
            available = available
                .checked_sub(calls::cost(&value))
                .ok_or_else(|| err(s, "引数の記録上限です"))?;
            args.push((name.clone(), value.clone()));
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
        for (name, v) in &closure.captured {
            available = available
                .checked_sub(calls::cost(&v.value))
                .ok_or_else(|| err(s, "引数の記録上限です"))?;
            args.push((name.clone(), v.value.clone()));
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
        let guard = self.guard.take();
        let (end, result) = if let Expr::Block(b) = &*expr.body {
            self.block(&b.block, true)?;
            self.check_control(s)?;
            self.returning
                .take()
                .unwrap_or((b.block.brace_token.span.close(), None))
        } else {
            (expr.body.span(), Some(self.initializer(&expr.body)?))
        };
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
