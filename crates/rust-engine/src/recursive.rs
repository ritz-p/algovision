//! Inline, immutable Option<Box<Node>> trees. Matrix row zero is the root,
//! links hold row numbers, and -1 denotes an empty child.
use super::*;
use syn::{GenericArgument, PathArguments, Type};

fn inner<'a>(t: &'a Type, name: &str) -> Option<&'a Type> {
    let Type::Path(p) = t else { return None };
    if p.path.segments.len() != 1 {
        return None;
    }
    let seg = p.path.segments.first()?;
    if seg.ident != name {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(t) if args.args.len() == 1 => Some(t),
        _ => None,
    }
}
pub fn link(t: &Type, name: &syn::Ident) -> bool {
    matches!(inner(t,"Option").and_then(|a|inner(a,"Box")),Some(Type::Path(p)) if p.path.is_ident(name)||p.path.is_ident("Self"))
}
pub fn definitions(file: &syn::File) -> HashMap<String, Vec<usize>> {
    let mut result = HashMap::new();
    for item in &file.items {
        if let syn::Item::Struct(d) = item {
            let indices: Vec<_> = d
                .fields
                .iter()
                .enumerate()
                .filter_map(|(i, f)| link(&f.ty, &d.ident).then_some(i))
                .collect();
            if !indices.is_empty() {
                result.insert(d.ident.to_string(), indices);
            }
        }
    }
    result
}
fn child(e: &Expr) -> Option<&syn::ExprStruct> {
    let Expr::Call(some) = e else { return None };
    if some.args.len() != 1 || !matches!(&*some.func,Expr::Path(p) if p.path.is_ident("Some")) {
        return None;
    }
    let Expr::Call(boxed) = &some.args[0] else {
        return None;
    };
    if boxed.args.len() != 1
        || !matches!(&*boxed.func,Expr::Path(p) if p.path.segments.len()==2 && p.path.segments[0].ident=="Box"&&p.path.segments[1].ident=="new")
    {
        return None;
    }
    match &boxed.args[0] {
        Expr::Struct(st) => Some(st),
        _ => None,
    }
}
impl Machine<'_> {
    pub(super) fn tree_literal(
        &mut self,
        ty: String,
        st: &syn::ExprStruct,
    ) -> Result<(Value, Shape)> {
        let cols = self.records[&ty].len();
        let mut data = Vec::new();
        self.tree_node(&ty, st, &mut data)?;
        Ok((Value::Matrix { cols, data }, Shape::Tree(ty)))
    }
    fn tree_node(&mut self, ty: &str, st: &syn::ExprStruct, data: &mut Vec<i128>) -> Result<i128> {
        let cols = self.records[ty].len();
        let offset = data.len();
        if !st.path.is_ident(ty)
            || st.rest.is_some()
            || st.fields.len() != cols
            || offset + cols > MAX_ARRAY
        {
            return Err(err(
                st.span(),
                "同じ型の全フィールドを指定し、合計 8,192 要素以内にしてください",
            ));
        }
        data.resize(offset + cols, -1);
        let mut seen = vec![false; cols];
        for field in &st.fields {
            let syn::Member::Named(id) = &field.member else {
                return Err(err(field.span(), "名前が必要です"));
            };
            let j = self.records[ty]
                .iter()
                .position(|k| id == k)
                .ok_or_else(|| err(id.span(), "不明なフィールドです"))?;
            if seen[j] {
                return Err(err(id.span(), "重複したフィールドです"));
            }
            seen[j] = true;
            let v = if !self.links[ty].contains(&j) {
                let hint = self.record_types[ty][j].map(scalars::IntType::name);
                eval::int(
                    self.eval_with_hint(&field.expr, hint.as_deref())?,
                    field.expr.span(),
                )?
            } else if matches!(&field.expr,Expr::Path(p) if p.path.is_ident("None")) {
                -1
            } else {
                let sub = child(&field.expr).ok_or_else(|| {
                    err(
                        field.span(),
                        "None または Some(Box::new(構造体リテラル)) を指定してください",
                    )
                })?;
                self.tree_node(ty, sub, data)?
            };
            data[offset + j] = v;
        }
        Ok((offset / cols) as i128)
    }
    pub(super) fn tree_field(&mut self, f: &syn::ExprField) -> Result<Option<Value>> {
        let mut chain = vec![f];
        let mut base = &*f.base;
        while let Expr::MethodCall(m) = base {
            if m.method != "unwrap" || !m.args.is_empty() {
                return Ok(None);
            }
            base = &m.receiver;
            if let Expr::MethodCall(r) = base {
                if !(r.method == "as_ref" || r.method == "as_deref") || !r.args.is_empty() {
                    return Ok(None);
                }
                base = &r.receiver;
            }
            let Expr::Field(p) = base else {
                return Ok(None);
            };
            chain.push(p);
            base = &p.base;
        }
        let Expr::Path(_) = base else { return Ok(None) };
        let name = ident(base)?;
        let Shape::Tree(ty) = self.variable(&name, f.span())?.shape.clone() else {
            return Ok(None);
        };
        let mut row = 0;
        while let Some(field) = chain.pop() {
            let syn::Member::Named(id) = &field.member else {
                return Err(err(field.span(), "フィールド名が必要です"));
            };
            let col = self.records[&ty]
                .iter()
                .position(|k| id == k)
                .ok_or_else(|| err(id.span(), "不明なフィールドです"))?;
            let Value::Matrix { cols, data } = &self.variable(&name, f.span())?.value else {
                return Err(err(f.span(), "木の値が必要です"));
            };
            let index = row * cols + col;
            let value = *data
                .get(index)
                .ok_or_else(|| err(f.span(), "不正な子ノードです"))?;
            self.emit(
                field.span(),
                Action::ArrayRead {
                    name: name.clone(),
                    index,
                    value,
                },
            )?;
            if !self.links[&ty].contains(&col) {
                if !chain.is_empty() {
                    return Err(err(field.span(), "整数に子はありません"));
                }
                return Ok(Some(Value::Int(value)));
            }
            if chain.is_empty() {
                return Ok(Some(Value::Optional((value >= 0).then_some(value))));
            }
            row = usize::try_from(value).map_err(|_| err(field.span(), "子ノードが None です"))?;
        }
        Ok(None)
    }
}
