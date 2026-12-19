//! Lower vector-only records to named, individually tracked arrays. Methods
//! use the evaluator's existing checked Vec borrowing and write-back.
use super::*;
use std::collections::HashSet;
use syn::{
    parse_quote_spanned,
    visit::{self, Visit},
    visit_mut::{self, VisitMut},
    FnArg, Ident, Item, Stmt, Type,
};
#[derive(Default)]
struct Records {
    defs: HashMap<String, Vec<Ident>>,
    methods: HashMap<(String, String), (String, bool)>,
    names: Names,
    locals: HashMap<String, String>,
    failure: Option<Diagnostic>,
}
fn vector(t: &Type) -> bool {
    let Type::Path(p) = t else { return false };
    let Some(seg) = p.path.segments.last() else {
        return false;
    };
    seg.ident == "Vec"
        && matches!(&seg.arguments,syn::PathArguments::AngleBracketed(a) if a.args.len()==1 && matches!(&a.args[0],syn::GenericArgument::Type(t) if calls::integer_type(t)))
}
#[derive(Default)]
pub(super) struct Names {
    used: HashSet<String>,
    fields: HashMap<(String, String), String>,
    labels: HashMap<String, String>,
    next: usize,
}
impl<'ast> Visit<'ast> for Names {
    fn visit_ident(&mut self, id: &Ident) {
        self.used
            .insert(id.to_string().trim_start_matches("r#").into());
    }
    fn visit_token_stream(&mut self, tokens: &proc_macro2::TokenStream) {
        self.reserve(tokens.clone());
    }
}
impl Names {
    fn reserve(&mut self, tokens: proc_macro2::TokenStream) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Ident(id) => self.visit_ident(&id),
                proc_macro2::TokenTree::Group(g) => self.reserve(g.stream()),
                _ => {}
            }
        }
    }
    pub(super) fn allocate(&mut self, preferred: String) -> String {
        if self.used.insert(preferred.clone()) {
            return preferred;
        }
        loop {
            self.next += 1;
            let fresh = format!("__av_record_{}", self.next);
            if self.used.insert(fresh.clone()) {
                return fresh;
            }
        }
    }
    fn field(&mut self, base: &str, k: &Ident, span: Span) -> Ident {
        let base = base.trim_start_matches("r#");
        let key = k.to_string();
        let field = key.trim_start_matches("r#");
        let pair = (base.to_owned(), field.to_owned());
        if let Some(name) = self.fields.get(&pair) {
            return Ident::new(name, span);
        }
        let preferred = format!("{base}__{field}");
        let name = self.allocate(preferred.clone());
        if name != preferred {
            self.labels.insert(name.clone(), format!("{base}.{field}"));
        }
        self.fields.insert(pair, name.clone());
        Ident::new(&name, span)
    }
}
pub(super) fn lower(file: &mut syn::File) -> Result<HashMap<String, String>> {
    let mut r = Records::default();
    for item in &file.items {
        if let Item::Struct(st) = item {
            if !st.fields.is_empty()
                && st.fields.len() <= 8
                && st.generics.params.is_empty()
                && st.fields.iter().all(|f| f.ident.is_some() && vector(&f.ty))
            {
                r.defs.insert(
                    st.ident.to_string(),
                    st.fields.iter().filter_map(|f| f.ident.clone()).collect(),
                );
            }
        }
    }
    if r.defs.is_empty() {
        return Ok(HashMap::new());
    }
    // Reserve the whole input, including later declarations and macro arguments.
    r.names.visit_file(file);
    let mut receivers = HashMap::new();
    let mut items = Vec::new();
    for item in std::mem::take(&mut file.items) {
        match item {
            Item::Struct(st) if r.defs.contains_key(&st.ident.to_string()) => (),
            Item::Impl(imp) => {
                let ty = if let Type::Path(p) = &*imp.self_ty {
                    p.path
                        .get_ident()
                        .map(ToString::to_string)
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                let Some(fields) = r.defs.get(&ty) else {
                    items.push(Item::Impl(imp));
                    continue;
                };
                if imp.trait_.is_some() || !imp.generics.params.is_empty() {
                    return Err(err(imp.span(), "通常の impl を指定してください"));
                }
                for part in imp.items {
                    let syn::ImplItem::Fn(mut f) = part else {
                        return Err(err(part.span(), "メソッドが必要です"));
                    };
                    let s = f.span();
                    let Some(FnArg::Receiver(recv)) = f.sig.inputs.first() else {
                        return Err(err(s,"整数列の構造体には &self または &mut self のメソッドを指定してください"));
                    };
                    if recv.reference.is_none() {
                        return Err(err(s, "参照レシーバが必要です"));
                    }
                    let change = recv.mutability;
                    let method = f.sig.ident.to_string();
                    let id = r.names.allocate(format!(
                        "avrec_{}__{}",
                        ty.trim_start_matches("r#"),
                        method.trim_start_matches("r#")
                    ));
                    receivers.insert(id.clone(), ty.clone());
                    r.methods
                        .insert((ty.clone(), method), (id.clone(), change.is_some()));
                    f.sig.ident = Ident::new(&id, s);
                    let original = std::mem::take(&mut f.sig.inputs);
                    for k in fields {
                        let n = r.names.field("self", k, s);
                        f.sig
                            .inputs
                            .push(parse_quote_spanned!(s=>#n: & #change Vec<i32>));
                    }
                    f.sig.inputs.extend(original.into_iter().skip(1));
                    items.push(Item::Fn(syn::ItemFn {
                        attrs: f.attrs,
                        vis: f.vis,
                        sig: f.sig,
                        block: Box::new(f.block),
                    }));
                }
            }
            other => items.push(other),
        }
    }
    for item in &mut items {
        if let Item::Fn(f) = item {
            r.locals.clear();
            if let Some(ty) = receivers.get(&f.sig.ident.to_string()) {
                r.locals.insert("self".into(), ty.clone());
            }
            r.visit_block_mut(&mut f.block);
        }
    }
    file.items = items;
    if let Some(e) = r.failure {
        return Err(e);
    }
    Ok(r.names.labels)
}
// Rename producers and consumers together, after dependency tracking has finished.
pub(super) fn label_trace(events: &mut [Event], labels: &HashMap<String, String>) {
    if labels.is_empty() {
        return;
    }
    let label = |name: &mut String| {
        if let Some(display) = labels.get(name) {
            name.clone_from(display);
        }
    };
    for event in events {
        match &mut event.action {
            Action::FunctionEntered { args, .. } => {
                for (name, _) in args {
                    label(name);
                }
            }
            Action::Comparison { left, right, .. } => {
                for access in [left, right].into_iter().flatten() {
                    label(&mut access.name);
                }
            }
            Action::VariableDeclared { name, .. }
            | Action::VariableChanged { name, .. }
            | Action::ArrayCreated { name, .. }
            | Action::ArrayRead { name, .. }
            | Action::ArrayWrite { name, .. }
            | Action::ArrayRemove { name, .. }
            | Action::ArraySwap { name, .. } => label(name),
            _ => {}
        }
        if let Some(flow) = &mut event.flow {
            if let Some((name, _)) = &mut flow.data.moved {
                label(name);
            }
            for arg in &mut flow.args {
                if let Some(borrow) = &mut arg.borrow {
                    label(&mut borrow.name);
                }
            }
        }
    }
}
impl Records {
    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        let saved = self.locals.clone();
        f(self);
        self.locals = saved;
    }
    fn condition_and_body(&mut self, condition: &mut Expr, body: &mut syn::Block) {
        self.visit_expr_mut(condition);
        if let Expr::Let(test) = condition {
            self.visit_pat(&test.pat);
        }
        self.visit_block_mut(body);
    }
    fn lowered_field(&mut self, e: &Expr) -> Option<(Ident, bool)> {
        let Expr::Field(f) = e else { return None };
        let syn::Member::Named(k) = &f.member else {
            return None;
        };
        let base = ident(&f.base).ok()?;
        let ty = self.locals.get(&base)?;
        self.defs[ty]
            .contains(k)
            .then(|| (self.names.field(&base, k, e.span()), base == "self"))
    }
}
// A pattern can hide several record names, including inside tuples and Some(...).
impl<'ast> Visit<'ast> for Records {
    fn visit_pat_ident(&mut self, p: &'ast syn::PatIdent) {
        self.locals.remove(&p.ident.to_string());
        visit::visit_pat_ident(self, p);
    }
}
impl VisitMut for Records {
    fn visit_item_fn_mut(&mut self, f: &mut syn::ItemFn) {
        // A nested fn cannot capture a record or its receiver from the caller.
        let outer = std::mem::take(&mut self.locals);
        for arg in &f.sig.inputs {
            if let syn::FnArg::Typed(p) = arg {
                self.visit_pat(&p.pat);
            }
        }
        self.visit_block_mut(&mut f.block);
        self.locals = outer;
    }
    fn visit_expr_for_loop_mut(&mut self, f: &mut syn::ExprForLoop) {
        self.visit_expr_mut(&mut f.expr);
        self.scoped(|this| {
            this.visit_pat(&f.pat);
            this.visit_block_mut(&mut f.body);
        });
    }
    fn visit_expr_closure_mut(&mut self, c: &mut syn::ExprClosure) {
        self.scoped(|this| {
            for p in &c.inputs {
                this.visit_pat(p);
            }
            this.visit_expr_mut(&mut c.body);
        });
    }
    fn visit_arm_mut(&mut self, arm: &mut syn::Arm) {
        self.scoped(|this| {
            this.visit_pat(&arm.pat);
            visit_mut::visit_arm_mut(this, arm);
        });
    }
    fn visit_expr_if_mut(&mut self, branch: &mut syn::ExprIf) {
        self.scoped(|this| this.condition_and_body(&mut branch.cond, &mut branch.then_branch));
        if let Some((_, other)) = &mut branch.else_branch {
            self.visit_expr_mut(other);
        }
    }
    fn visit_expr_while_mut(&mut self, w: &mut syn::ExprWhile) {
        self.scoped(|this| this.condition_and_body(&mut w.cond, &mut w.body));
    }
    fn visit_block_mut(&mut self, b: &mut syn::Block) {
        let saved = self.locals.clone();
        for mut stmt in std::mem::take(&mut b.stmts) {
            if let Stmt::Local(l) = &stmt {
                if let (Ok((name, mutable)), Some(init)) = (binding(&l.pat), &l.init) {
                    if let Expr::Struct(st) = &*init.expr {
                        let ty = st
                            .path
                            .get_ident()
                            .map(ToString::to_string)
                            .unwrap_or_default();
                        if let Some(fields) = self.defs.get(&ty).cloned() {
                            if st.rest.is_some()
                                || st.fields.len() != fields.len()
                                || fields.iter().any(|k| {
                                    !st.fields
                                        .iter()
                                        .any(|f| matches!(&f.member,syn::Member::Named(n) if n==k))
                                })
                            {
                                self.failure = Some(err(
                                    st.span(),
                                    "すべての配列フィールドを初期化してください",
                                ));
                                return;
                            }
                            let mut names: Vec<Pat> = Vec::new();
                            let mut values = Vec::new();
                            for f in &st.fields {
                                let syn::Member::Named(k) = &f.member else {
                                    continue;
                                };
                                let id = self.names.field(&name, k, f.span());
                                let mut value = f.expr.clone();
                                self.visit_expr_mut(&mut value);
                                let change = mutable.then(|| syn::token::Mut(f.span()));
                                names.push(parse_quote_spanned!(f.span()=> #change #id));
                                values.push(value);
                            }
                            if self.locals.contains_key(&name) && values.len() > 1 {
                                // Keep the initializers together until all reads of the outer
                                // record are complete. Do not expose temporary names in the trace.
                                b.stmts.push(parse_quote_spanned!(l.span()=>
                                    let __av_vec_fields(#(#names),*) = (#(#values),*);
                                ));
                            } else {
                                for (pat, value) in names.into_iter().zip(values) {
                                    b.stmts
                                        .push(parse_quote_spanned!(pat.span()=>let #pat=#value;));
                                }
                            }
                            self.locals.insert(name, ty);
                            continue;
                        }
                    }
                }
            }
            self.visit_stmt_mut(&mut stmt);
            if let Stmt::Local(l) = &stmt {
                self.visit_pat(&l.pat);
            }
            b.stmts.push(stmt)
        }
        self.locals = saved;
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        if input::macro_path(&m.path) {
            if let Ok(fields) = input::fields(m) {
                for f in fields {
                    self.locals.remove(&f.name.to_string());
                }
            }
            return;
        }
        syntax_ext::visit_macro_args(self, m);
    }
    fn visit_expr_assign_mut(&mut self, a: &mut syn::ExprAssign) {
        // Only whole receiver fields are reference parameters. Indexing and
        // method calls already operate on the referenced Vec.
        let mut target = &*a.left;
        while let Expr::Paren(p) = target {
            target = &p.expr;
        }
        if let Some((name, true)) = self.lowered_field(target) {
            *a.left = parse_quote_spanned!(target.span()=> *#name);
        }
        visit_mut::visit_expr_assign_mut(self, a);
    }
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        let s = e.span();
        if let Some((name, _)) = self.lowered_field(e) {
            *e = parse_quote_spanned!(s=>#name);
            return;
        }
        if let Expr::MethodCall(c) = e {
            if let Ok(base) = ident(&c.receiver) {
                if let Some(ty) = self.locals.get(&base) {
                    if let Some((method, change)) =
                        self.methods.get(&(ty.clone(), c.method.to_string()))
                    {
                        let id = Ident::new(method, s);
                        let mut args = vec![];
                        for k in &self.defs[ty] {
                            let n = self.names.field(&base, k, s);
                            let arg: Expr = if *change {
                                parse_quote_spanned!(s=>&mut #n)
                            } else {
                                parse_quote_spanned!(s=>& #n)
                            };
                            args.push(arg)
                        }
                        args.extend(c.args.clone());
                        *e = parse_quote_spanned!(s=>#id(#(#args),*));
                    }
                }
            }
        }
        visit_mut::visit_expr_mut(self, e)
    }
}
