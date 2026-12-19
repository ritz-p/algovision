//! Expand constructors before vector_record splits records into their fields.
//! Arguments are evaluated once in caller order, even when reused by fields.
use super::*;
use syn::{
    parse_quote_spanned,
    visit::Visit,
    visit_mut::{self, VisitMut},
    FnArg, Ident, Item, Stmt, Type,
};
#[derive(Default)]
struct Calls {
    names: vector_record::Names,
    globals: HashMap<String, syn::Path>,
    constructors: HashMap<String, (Ident, syn::ImplItemFn)>,
    functions: HashMap<String, Ident>,
    error: Option<Diagnostic>,
}
#[derive(Default)]
struct Rename(HashMap<String, syn::Path>);
impl Visit<'_> for Rename {
    fn visit_pat_ident(&mut self, p: &syn::PatIdent) {
        self.0.remove(&p.ident.to_string());
        syn::visit::visit_pat_ident(self, p)
    }
}
impl VisitMut for Rename {
    fn visit_block_mut(&mut self, b: &mut syn::Block) {
        let mut scope = Rename(self.0.clone());
        for stmt in &mut b.stmts {
            scope.visit_stmt_mut(stmt);
            if let Stmt::Local(l) = stmt {
                scope.visit_pat(&l.pat)
            }
        }
    }
    fn visit_expr_for_loop_mut(&mut self, f: &mut syn::ExprForLoop) {
        self.visit_expr_mut(&mut f.expr);
        let mut nested = Rename(self.0.clone());
        nested.visit_pat(&f.pat);
        nested.visit_block_mut(&mut f.body);
    }
    fn visit_expr_closure_mut(&mut self, c: &mut syn::ExprClosure) {
        let mut nested = Rename(self.0.clone());
        for p in &c.inputs {
            nested.visit_pat(p)
        }
        nested.visit_expr_mut(&mut c.body)
    }
    fn visit_arm_mut(&mut self, a: &mut syn::Arm) {
        let mut nested = Rename(self.0.clone());
        nested.visit_pat(&a.pat);
        visit_mut::visit_arm_mut(&mut nested, a)
    }
    fn visit_expr_path_mut(&mut self, p: &mut syn::ExprPath) {
        if let Some(id) = p.path.get_ident().and_then(|k| self.0.get(&k.to_string())) {
            p.path = id.clone()
        }
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        syntax_ext::visit_macro_args(self, m)
    }
}
impl Calls {
    fn fresh(&mut self, id: &Ident) -> Ident {
        let name = self.names.allocate(format!(
            "__ctor_{}",
            id.to_string().trim_start_matches("r#")
        ));
        Ident::new(&name, id.span())
    }
    fn expand(&mut self, e: &mut Expr, stmts: &mut Vec<Stmt>) -> Result<()> {
        let Expr::Call(call) = e else { return Ok(()) };
        let Expr::Path(p) = &*call.func else {
            return Ok(());
        };
        let Some((ty, method)) = self.constructors.get(&input::path(&p.path)).cloned() else {
            return Ok(());
        };
        if method.sig.inputs.len() != call.args.len() {
            return Err(err(e.span(), "コンストラクタの引数の数が一致しません"));
        }
        // Qualify free constant names before moving expressions into the caller.
        let mut rename = Rename(self.globals.clone());
        for (arg, value) in method.sig.inputs.iter().zip(&call.args) {
            let FnArg::Typed(arg) = arg else {
                return Err(err(arg.span(), "引数が必要です"));
            };
            let Pat::Ident(pat) = &*arg.pat else {
                return Err(err(arg.span(), "引数名が必要です"));
            };
            let fresh = self.fresh(&pat.ident);
            let t = &arg.ty;
            let change = pat.mutability;
            stmts.push(parse_quote_spanned!(value.span()=>let #change #fresh:#t=#value;));
            rename.0.insert(pat.ident.to_string(), fresh.into());
        }
        let mut body = method.block;
        // Rewrite associated calls without recursively expanding constructors.
        let mut rewrite = StaticCalls(&self.functions, &ty);
        rewrite.visit_block_mut(&mut body);
        let Some(Stmt::Expr(Expr::Struct(mut result), None)) = body.stmts.pop() else {
            return Err(err(body.span(), "末尾に構造体リテラルが必要です"));
        };
        if !result.path.is_ident("Self") && !result.path.is_ident(&ty) {
            return Err(err(result.span(), "戻り値の型が違います"));
        }
        for mut stmt in body.stmts {
            match &mut stmt {
                Stmt::Local(l) => {
                    let Pat::Ident(pat) = &mut l.pat else {
                        return Err(err(l.span(), "単純な変数名が必要です"));
                    };
                    if let Some(init) = &mut l.init {
                        rename.visit_expr_mut(&mut init.expr)
                    }
                    let fresh = self.fresh(&pat.ident);
                    rename.0.insert(pat.ident.to_string(), fresh.clone().into());
                    pat.ident = fresh;
                }
                Stmt::Expr(Expr::ForLoop(f), _) => {
                    rename.visit_expr_for_loop_mut(f);
                }
                _ => {
                    return Err(err(
                        stmt.span(),
                        "コンストラクタの初期化は let と for に対応しています",
                    ))
                }
            }
            stmts.push(stmt);
        }
        result.path = ty.into();
        for field in &mut result.fields {
            rename.visit_expr_mut(&mut field.expr);
            field.colon_token = Some(Default::default());
        }
        *e = Expr::Struct(result);
        Ok(())
    }
}
struct StaticCalls<'a>(&'a HashMap<String, Ident>, &'a Ident);
impl VisitMut for StaticCalls<'_> {
    fn visit_expr_struct_mut(&mut self, e: &mut syn::ExprStruct) {
        if e.path.is_ident("Self") {
            e.path = self.1.clone().into();
        }
        visit_mut::visit_expr_struct_mut(self, e);
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        syntax_ext::visit_macro_args(self, m)
    }
    fn visit_expr_call_mut(&mut self, c: &mut syn::ExprCall) {
        if let Expr::Path(p) = &mut *c.func {
            let path = input::path(&p.path);
            let name = path
                .strip_prefix("Self::")
                .map(|item| format!("{}::{}", self.1, item))
                .unwrap_or(path);
            if let Some(id) = self.0.get(&name) {
                p.path = id.clone().into();
            }
        }
        visit_mut::visit_expr_call_mut(self, c);
    }
}
impl VisitMut for Calls {
    fn visit_block_mut(&mut self, b: &mut syn::Block) {
        for mut stmt in std::mem::take(&mut b.stmts) {
            self.visit_stmt_mut(&mut stmt);
            if let Stmt::Local(l) = &mut stmt {
                if let Some(init) = &mut l.init {
                    if let Err(e) = self.expand(&mut init.expr, &mut b.stmts) {
                        self.error = Some(e);
                        return;
                    }
                }
            }
            b.stmts.push(stmt);
        }
    }
    fn visit_expr_call_mut(&mut self, c: &mut syn::ExprCall) {
        if let Expr::Path(p) = &mut *c.func {
            if let Some(id) = self.functions.get(&input::path(&p.path)) {
                p.path = id.clone().into();
            }
        }
        visit_mut::visit_expr_call_mut(self, c)
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        syntax_ext::visit_macro_args(self, m)
    }
}
pub(super) fn lower(file: &mut syn::File) -> Result<()> {
    if !file.items.iter().any(|i| matches!(i, Item::Impl(_))) {
        return Ok(());
    }
    let mut calls = Calls::default();
    calls.names.visit_file(file);
    let mut functions = Vec::new();
    for item in &mut file.items {
        if let Item::Const(c) = item {
            let id = &c.ident;
            calls
                .globals
                .insert(id.to_string(), parse_quote_spanned!(id.span()=>crate::#id));
        }
        let Item::Impl(imp) = item else { continue };
        let Type::Path(t) = &*imp.self_ty else {
            continue;
        };
        let Some(ty) = t.path.get_ident() else {
            continue;
        };
        if imp.trait_.is_some() || !imp.generics.params.is_empty() {
            continue;
        }
        for member in std::mem::take(&mut imp.items) {
            if !matches!(&member,syn::ImplItem::Fn(f) if f.sig.receiver().is_none()) {
                imp.items.push(member);
                continue;
            }
            let syn::ImplItem::Fn(mut f) = member else {
                unreachable!()
            };
            if !f.sig.generics.params.is_empty()
                || f.sig.asyncness.is_some()
                || f.sig.unsafety.is_some()
            {
                return Err(err(f.span(), "通常の関連関数に対応しています"));
            }
            let key = format!("{}::{}", ty, f.sig.ident);
            if calls.constructors.contains_key(&key) || calls.functions.contains_key(&key) {
                return Err(err(f.span(), "関連関数名が重複しています"));
            }
            if matches!(&f.sig.output,syn::ReturnType::Type(_,ret) if matches!(&**ret,Type::Path(p) if p.path.is_ident("Self")||p.path.is_ident(ty)))
            {
                calls.constructors.insert(key, (ty.clone(), f));
            } else {
                let id = calls.fresh(&f.sig.ident);
                calls.functions.insert(key, id.clone());
                f.sig.ident = id;
                functions.push((
                    ty.clone(),
                    syn::ItemFn {
                        attrs: f.attrs,
                        vis: f.vis,
                        sig: f.sig,
                        block: Box::new(f.block),
                    },
                ));
            }
        }
    }
    // All names must be known first, including those from later impl blocks.
    for item in &mut file.items {
        let Item::Impl(imp) = item else { continue };
        let Type::Path(t) = &*imp.self_ty else {
            continue;
        };
        let Some(owner) = t.path.get_ident() else {
            continue;
        };
        if imp.trait_.is_some() || !imp.generics.params.is_empty() {
            continue;
        }
        let mut rewrite = StaticCalls(&calls.functions, owner);
        for item in &mut imp.items {
            if let syn::ImplItem::Fn(f) = item {
                rewrite.visit_block_mut(&mut f.block);
            }
        }
    }
    for (owner, mut f) in functions {
        StaticCalls(&calls.functions, &owner).visit_block_mut(&mut f.block);
        file.items.push(Item::Fn(f));
    }
    calls.visit_file_mut(file);
    if let Some(e) = calls.error {
        return Err(e);
    }
    Ok(())
}
