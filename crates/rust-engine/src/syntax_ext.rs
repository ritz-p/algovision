//! Normalize a restricted set of declarations to the existing bounded evaluator.
use super::*;
use syn::{
    parse_quote_spanned,
    visit_mut::{self, VisitMut},
    FnArg, Item, Type,
};

#[derive(Default)]
struct Lower {
    tags: HashMap<String, usize>,
    types: Vec<String>,
    fields: Vec<String>,
    owner: Option<String>,
}
impl Lower {
    fn tag(&self, p: &syn::Path) -> Option<syn::ExprLit> {
        if p.segments.len() != 2 {
            return None;
        }
        let n = self
            .tags
            .get(&format!("{}::{}", p.segments[0].ident, p.segments[1].ident))?;
        let lit = syn::LitInt::new(&n.to_string(), p.span());
        Some(parse_quote_spanned!(p.span()=> #lit))
    }
}
fn macro_expression(m: &syn::Macro) -> Option<Expr> {
    if !m.path.is_ident("println")
        && !m.path.is_ident("print")
        && !m.path.is_ident("format")
        && !m.path.is_ident("vec")
    {
        return None;
    }
    // Both argument lists and vec![expr; n] can be parsed inside brackets.
    // Leave unsupported syntax for the ordinary evaluator diagnostic.
    let s = m.span();
    let mut group = proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.tokens.clone());
    group.set_span(s);
    syn::parse2::<Expr>(proc_macro2::TokenTree::Group(group).into()).ok()
}

// syn leaves macro tokens opaque. Retain parsed arguments with local items
// for the same lifetime as the file so lexical lookup and inference agree.
pub(super) fn macro_blocks(file: &syn::File) -> Vec<Expr> {
    use syn::visit::Visit;
    #[derive(Default)]
    struct Arguments(Vec<Expr>);
    impl<'ast> Visit<'ast> for Arguments {
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            if let Some(expr) = macro_expression(m) {
                self.0.push(expr);
            }
        }
    }
    let mut args = Arguments::default();
    args.visit_file(file);
    let mut i = 0;
    while i < args.0.len() {
        let mut nested = Arguments::default();
        nested.visit_expr(&args.0[i]);
        args.0.extend(nested.0);
        i += 1;
    }
    args.0
}

pub(super) fn visit_macro_args(visitor: &mut impl VisitMut, m: &mut syn::Macro) {
    let s = m.span();
    let Some(mut args) = macro_expression(m) else {
        return;
    };
    visitor.visit_expr_mut(&mut args);
    let rewritten: syn::Macro = match args {
        Expr::Array(a) => {
            let elements = a.elems;
            parse_quote_spanned!(s=>vec![#elements])
        }
        Expr::Repeat(a) => {
            let expr = a.expr;
            let len = a.len;
            parse_quote_spanned!(s=>vec![#expr;#len])
        }
        _ => return,
    };
    m.tokens = rewritten.tokens;
}
impl VisitMut for Lower {
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        visit_macro_args(self, m);
    }
    fn visit_type_mut(&mut self, t: &mut Type) {
        if matches!(t,Type::Path(p) if self.types.iter().any(|n| p.path.is_ident(n.as_str()))) {
            *t = parse_quote_spanned!(t.span()=>i32);
        } else {
            visit_mut::visit_type_mut(self, t)
        }
    }
    fn visit_pat_mut(&mut self, p: &mut Pat) {
        // Scalar Reverse values are represented by their payload in bindings.
        if let Pat::TupleStruct(t) = p {
            if matches!(
                input::path(&t.path).as_str(),
                "Reverse" | "std::cmp::Reverse"
            ) && t.elems.len() == 1
                && matches!(t.elems[0], Pat::Ident(_) | Pat::Wild(_))
            {
                *p = t.elems[0].clone();
                return;
            }
        }
        if let Pat::Path(path) = p {
            if let Some(lit) = self.tag(&path.path) {
                *p = Pat::Lit(lit);
                return;
            }
        }
        visit_mut::visit_pat_mut(self, p)
    }
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        let s = e.span();
        if let Expr::If(branch) = e {
            if let Expr::Let(test) = &*branch.cond {
                let pat = &test.pat;
                let subject = &test.expr;
                let yes = &branch.then_branch;
                let no = branch
                    .else_branch
                    .as_ref()
                    .map(|(_, expr)| *expr.clone())
                    .unwrap_or_else(|| parse_quote_spanned!(s=>{}));
                *e = parse_quote_spanned!(s=>match #subject { #pat => #yes, _ => #no });
            }
        }
        if let Expr::Path(path) = e {
            if let Some(lit) = self.tag(&path.path) {
                *e = Expr::Lit(lit);
                return;
            }
        }
        if let Expr::MethodCall(call) = e {
            if matches!(&*call.receiver,Expr::Path(p) if p.path.is_ident("self")) {
                if let Some(ty) = &self.owner {
                    let id = syn::Ident::new(
                        &format!(
                            "__av_{}_{}_{}",
                            ty.len(),
                            ty.trim_start_matches("r#"),
                            call.method.to_string().trim_start_matches("r#")
                        ),
                        s,
                    );
                    let args = &call.args;
                    // The generated first argument is already a reference.
                    *e = parse_quote_spanned!(s=>#id(__av_self, #args));
                    visit_mut::visit_expr_mut(self, e);
                    return;
                }
            }
        }
        if let Expr::Field(f) = e {
            if matches!(&*f.base,Expr::Path(p) if p.path.is_ident("self")) {
                if let syn::Member::Named(k) = &f.member {
                    if let Some(i) = self.fields.iter().position(|x| k == x) {
                        *e = parse_quote_spanned!(s=>__av_self[#i]);
                        return;
                    }
                }
            }
        }
        visit_mut::visit_expr_mut(self, e)
    }
}
pub(super) fn lower(file: &mut syn::File, records: &HashMap<String, Vec<String>>) -> Result<()> {
    let mut lower = Lower::default();
    let mut items = vec![];
    for item in std::mem::take(&mut file.items) {
        match item {
            Item::Enum(d) => {
                let name = d.ident.to_string();
                if !d.generics.params.is_empty()
                    || d.variants.is_empty()
                    || lower.types.contains(&name)
                    || records.contains_key(&name)
                {
                    return Err(err(d.span(), "単純な列挙型を指定してください"));
                }
                for v in d.variants {
                    let n = lower.tags.len();
                    if !matches!(v.fields, syn::Fields::Unit)
                        || v.discriminant.is_some()
                        || lower
                            .tags
                            .insert(format!("{}::{}", name, v.ident), n)
                            .is_some()
                    {
                        return Err(err(v.span(), "値を持たない列挙子だけに対応しています"));
                    }
                }
                lower.types.push(name);
            }
            Item::Impl(block) => {
                let Type::Path(ref base) = *block.self_ty else {
                    return Err(err(block.span(), "構造体名が必要です"));
                };
                let ty = base
                    .path
                    .get_ident()
                    .ok_or_else(|| err(block.span(), "構造体名が必要です"))?
                    .to_string();
                if block.trait_.is_some() || !block.generics.params.is_empty() {
                    return Err(err(block.span(), "通常の impl に対応しています"));
                }
                lower.fields = records
                    .get(&ty)
                    .ok_or_else(|| err(block.span(), "未定義の構造体です"))?
                    .clone();
                lower.owner = Some(ty.clone());
                for member in block.items {
                    let syn::ImplItem::Fn(mut m) = member else {
                        return Err(err(member.span(), "メソッドが必要です"));
                    };
                    let s = m.span();
                    let Some(FnArg::Receiver(r)) = m.sig.inputs.first() else {
                        return Err(err(s, "&self または &mut self が必要です"));
                    };
                    if r.reference.is_none() || r.colon_token.is_some() {
                        return Err(err(s, "参照レシーバが必要です"));
                    }
                    let mutable = r.mutability;
                    m.sig.inputs[0] = parse_quote_spanned!(s=>__av_self: & #mutable [i32]);
                    m.sig.ident = syn::Ident::new(
                        &format!(
                            "__av_{}_{}_{}",
                            ty.len(),
                            ty.trim_start_matches("r#"),
                            m.sig.ident.to_string().trim_start_matches("r#")
                        ),
                        s,
                    );
                    lower.visit_block_mut(&mut m.block);
                    items.push(Item::Fn(syn::ItemFn {
                        attrs: m.attrs,
                        vis: m.vis,
                        sig: m.sig,
                        block: Box::new(m.block),
                    }))
                }
                lower.owner = None;
                lower.fields.clear()
            }
            Item::Fn(ref f) if f.sig.ident.to_string().starts_with("__av_") => {
                return Err(err(f.span(), "予約された関数名です"))
            }
            other => items.push(other),
        }
    }
    for item in &mut items {
        if let Item::Fn(f) = item {
            let n = lower.types.len();
            if !f.sig.generics.params.is_empty() {
                let sig = &mut f.sig;
                if sig.ident == "main"
                    || sig.generics.params.len() > 4
                    || sig.generics.where_clause.is_some()
                {
                    return Err(err(sig.span(), "整数型パラメータ 1〜4 個に対応しています"));
                }
                for parameter in &sig.generics.params {
                    let syn::GenericParam::Type(t) = parameter else {
                        return Err(err(sig.span(), "型パラメータが必要です"));
                    };
                    if t.default.is_some()||t.bounds.iter().any(|b|!matches!(b,syn::TypeParamBound::Trait(tr) if ["Copy","Ord","PartialOrd","Eq","PartialEq"].iter().any(|k|tr.path.is_ident(k)))){return Err(err(sig.span(),"未対応の型制約です"))}
                    if lower.types.contains(&t.ident.to_string()) {
                        return Err(err(t.span(), "型名が重複しています"));
                    }
                    lower.types.push(t.ident.to_string());
                }
                sig.generics = Default::default()
            }
            lower.visit_item_fn_mut(f);
            lower.types.truncate(n);
        }
    }
    file.items = items;
    Ok(())
}
impl Machine<'_> {
    pub(super) fn record_call(&self, m: &syn::ExprMethodCall) -> Option<syn::ExprCall> {
        let var = self.variable(&ident(&m.receiver).ok()?, m.span()).ok()?;
        let Shape::Record(ty) = &var.shape else {
            return None;
        };
        let id = format!("__av_{}_{}_{}", ty.len(), ty, m.method);
        let f = self.functions.get(&id)?;
        let FnArg::Typed(p) = &f.sig.inputs[0] else {
            return None;
        };
        let Type::Reference(t) = &*p.ty else {
            return None;
        };
        let mutable = t.mutability;
        let recv = &m.receiver;
        let name = syn::Ident::new(&id, m.span());
        let mut call: syn::ExprCall = parse_quote_spanned!(m.span()=>#name(& #mutable #recv));

        call.args.extend(m.args.clone());
        Some(call)
    }
}
