//! Lower vector-only records to named, individually tracked arrays. Methods
//! use the evaluator's existing checked Vec borrowing and write-back.
use super::*;
use syn::{
    parse_quote_spanned,
    visit_mut::{self, VisitMut},
    FnArg, Ident, Item, Stmt, Type,
};
#[derive(Default)]
struct Records {
    defs: HashMap<String, Vec<Ident>>,
    methods: HashMap<(String, String), bool>,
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
fn field(base: &str, k: &Ident, s: Span) -> Ident {
    Ident::new(
        &format!(
            "{}__{}",
            base.trim_start_matches("r#"),
            k.to_string().trim_start_matches("r#")
        ),
        s,
    )
}
fn method(ty: &str, k: &Ident, s: Span) -> Ident {
    field(&format!("avrec_{}", ty.trim_start_matches("r#")), k, s)
}
pub(super) fn lower(file: &mut syn::File) -> Result<()> {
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
        return Ok(());
    }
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
                    r.methods
                        .insert((ty.clone(), f.sig.ident.to_string()), change.is_some());
                    f.sig.ident = method(&ty, &f.sig.ident, s);
                    let original = std::mem::take(&mut f.sig.inputs);
                    for k in fields {
                        let n = field("self", k, s);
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
            if let Some((ty, _)) = r.methods.keys().find(|(ty, k)| {
                method(
                    ty,
                    &Ident::new(k.trim_start_matches("r#"), f.span()),
                    f.span(),
                ) == f.sig.ident
            }) {
                r.locals.insert("self".into(), ty.clone());
            }
            r.visit_block_mut(&mut f.block);
        }
    }
    file.items = items;
    if let Some(e) = r.failure {
        return Err(e);
    }
    Ok(())
}
impl Records {
    fn lowered_field(&self, e: &Expr) -> Option<(Ident, bool)> {
        let Expr::Field(f) = e else { return None };
        let syn::Member::Named(k) = &f.member else {
            return None;
        };
        let base = ident(&f.base).ok()?;
        let ty = self.locals.get(&base)?;
        self.defs[ty]
            .contains(k)
            .then(|| (field(&base, k, e.span()), base == "self"))
    }
}
impl VisitMut for Records {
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
                                let id = field(&name, k, f.span());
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
                    self.visit_stmt_mut(&mut stmt);
                    self.locals.remove(&name);
                    b.stmts.push(stmt);
                    continue;
                }
            }
            self.visit_stmt_mut(&mut stmt);
            b.stmts.push(stmt)
        }
        self.locals = saved;
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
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
                    if let Some(change) = self.methods.get(&(ty.clone(), c.method.to_string())) {
                        let id = method(ty, &c.method, s);
                        let mut args = vec![];
                        for k in &self.defs[ty] {
                            let n = field(&base, k, s);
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
