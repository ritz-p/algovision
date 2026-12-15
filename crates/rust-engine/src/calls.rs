use super::*;
use syn::{FnArg, ItemFn, ReturnType, Type};

const MAX_DEPTH: usize = 32;

pub fn cost(v: &Value) -> usize {
    match v {
        Value::Array(a) => 16 * a.len(),
        Value::Matrix { data, .. } => 16 * data.len(),
        _ => 16,
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Int,
    Bool,
    Vector,
}
fn kind(ty: &Type) -> Result<Kind> {
    if let Type::Path(p) = ty {
        if let Some(id) = p.path.get_ident() {
            match id.to_string().as_str() {
                "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                    return Ok(Kind::Int)
                }
                "bool" => return Ok(Kind::Bool),
                _ => (),
            }
        }
        if p.path.segments.len() == 1 && p.path.segments[0].ident == "Vec" {
            if let syn::PathArguments::AngleBracketed(a) = &p.path.segments[0].arguments {
                if let Some(syn::GenericArgument::Type(t)) = a.args.first() {
                    if a.args.len() == 1 && matches!(kind(t)?, Kind::Int) {
                        return Ok(Kind::Vector);
                    }
                }
            }
        }
    }
    Err(err(
        ty.span(),
        "関数の引数と戻り値には整数、bool、整数の Vec を指定してください",
    ))
}
fn check(ty: &Type, v: &Value, s: Span) -> Result<()> {
    if matches!(
        (kind(ty)?, v),
        (Kind::Int, Value::Int(_)) | (Kind::Bool, Value::Bool(_)) | (Kind::Vector, Value::Array(_))
    ) {
        Ok(())
    } else {
        Err(err(s, "関数で指定した型と値が異なります"))
    }
}
pub fn definitions(file: &syn::File) -> Result<HashMap<String, &ItemFn>> {
    let mut defs = HashMap::new();
    for item in &file.items {
        let syn::Item::Fn(f) = item else {
            return Err(err(
                item.span(),
                "未対応: トップレベルには関数のみ定義できます",
            ));
        };
        let sig = &f.sig;
        let name = sig.ident.to_string();
        if name.len() > 80
            || sig.asyncness.is_some()
            || sig.unsafety.is_some()
            || sig.constness.is_some()
            || sig.abi.is_some()
            || sig.variadic.is_some()
            || !sig.generics.params.is_empty()
            || sig.generics.where_clause.is_some()
            || !f.attrs.is_empty()
            || !file.attrs.is_empty()
        {
            return Err(err(sig.span(), "未対応の関数定義です"));
        }
        if name == "main" && (!sig.inputs.is_empty() || !matches!(sig.output, ReturnType::Default))
        {
            return Err(err(sig.span(), "main に引数と戻り値は指定できません"));
        }
        if let ReturnType::Type(_, t) = &sig.output {
            kind(t)?;
        }
        let mut names = std::collections::HashSet::new();
        for arg in &sig.inputs {
            let FnArg::Typed(p) = arg else {
                return Err(err(arg.span(), "未対応の引数です"));
            };
            let (n, _) = binding(&p.pat)?;
            if n.len() > 80 || !names.insert(n) {
                return Err(err(arg.span(), "引数名が重複しているか長すぎます"));
            }
            kind(&p.ty)?;
        }
        if defs.insert(name, f).is_some() {
            return Err(err(sig.span(), "関数名が重複しています"));
        }
    }
    Ok(defs)
}

impl Machine<'_> {
    pub fn call(&mut self, c: &syn::ExprCall) -> Result<Option<Value>> {
        let s = c.span();
        let function = ident(&c.func)?;
        let f = *self
            .functions
            .get(&function)
            .ok_or_else(|| err(s, format!("未定義の関数です: {function}")))?;
        if function == "main" {
            return Err(err(s, "main は呼び出せません"));
        }
        if f.sig.inputs.len() != c.args.len() {
            return Err(err(s, "関数の引数の数が異なります"));
        }
        if self.calls.len() >= MAX_DEPTH {
            return Err(err(
                s,
                "呼び出し深度の上限（32 段）に達しました。再帰の終了条件を確認してください",
            ));
        }
        // Evaluate arguments in the caller, including any calls inside those expressions.
        let mut frame = Frame::default();
        let mut args = Vec::new();
        let mut available = self.budget;
        for (p, e) in f.sig.inputs.iter().zip(&c.args) {
            let FnArg::Typed(p) = p else {
                return Err(err(s, "引数が不正です"));
            };
            let (name, mutable) = binding(&p.pat)?;
            let value = self.eval(e)?;
            check(&p.ty, &value, e.span())?;
            available = available
                .checked_sub(cost(&value))
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            args.push((name.clone(), value.clone()));
            frame.vars.insert(
                name,
                Variable {
                    value,
                    mutable,
                    fixed: false,
                },
            );
        }
        self.sequence += 1;
        let id = self.sequence;
        let parent = self.calls.last().copied().unwrap_or(0);
        let caller_base = self.base;
        self.base = self.frames.len();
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
        let output = &f.sig.output;
        self.block(&f.block, matches!(output, ReturnType::Type(..)))?;
        let (end, result) = self
            .returning
            .take()
            .unwrap_or((f.block.brace_token.span.close(), None));
        match (output, &result) {
            (ReturnType::Type(_, ty), Some(v)) => check(ty, v, end)?,
            (ReturnType::Default, None) => (),
            _ => return Err(err(end, "関数の戻り値と宣言が一致しません")),
        }
        self.emit(
            end,
            Action::FunctionReturned {
                id,
                function,
                result: result.clone(),
            },
        )?;
        self.frames.pop();
        self.calls.pop();
        self.base = caller_base;
        Ok(result)
    }
}
