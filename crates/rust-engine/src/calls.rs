use super::*;
use syn::{FnArg, ItemFn, ReturnType, Type};

const MAX_DEPTH: usize = 32;

pub fn cost(v: &Value) -> usize {
    match v {
        Value::Text(t) => t.len() * 6 + 8,
        Value::Array(a) => 16 * a.len(),
        Value::Matrix { data, .. } => 16 * data.len(),
        _ => 16,
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Character,
    Int,
    Bool,
    Vector,
    Optional,
    Outcome,
}
pub fn integer_type(t: &Type) -> bool {
    matches!(kind(t), Ok(Kind::Int))
}
fn referenced(t: &syn::TypeReference) -> Result<Kind> {
    if let Type::Slice(a) = t.elem.as_ref() {
        if integer_type(&a.elem) {
            return Ok(Kind::Vector);
        }
    }
    kind(&t.elem)
}
fn kind(ty: &Type) -> Result<Kind> {
    if let Type::Path(p) = ty {
        if let Some(id) = p.path.get_ident() {
            match id.to_string().as_str() {
                "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                    return Ok(Kind::Int)
                }
                "bool" => return Ok(Kind::Bool),
                "String" => return Ok(Kind::Text),
                "char" => return Ok(Kind::Character),
                _ => (),
            }
        }
        if p.path.segments.len() == 1 {
            let seg = &p.path.segments[0];
            if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
                if a.args
                    .iter()
                    .all(|arg| matches!(arg,syn::GenericArgument::Type(t) if integer_type(t)))
                {
                    match (seg.ident.to_string().as_str(), a.args.len()) {
                        ("Option", 1) => return Ok(Kind::Optional),
                        ("Result", 2) => return Ok(Kind::Outcome),
                        _ => (),
                    }
                }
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
        "関数の引数と戻り値には整数、bool、整数の Vec、Option、Result を指定してください",
    ))
}
fn check(ty: &Type, v: &Value, s: Span) -> Result<()> {
    if matches!(
        (kind(ty)?, v),
        (Kind::Text, Value::Text(_))
            | (Kind::Character, Value::Character(_))
            | (Kind::Optional, Value::Optional(_))
            | (Kind::Outcome, Value::Outcome(_))
            | (Kind::Int, Value::Int(_))
            | (Kind::Bool, Value::Bool(_))
            | (Kind::Vector, Value::Array(_))
    ) {
        Ok(())
    } else {
        Err(err(s, "関数で指定した型と値が異なります"))
    }
}
pub fn definitions(file: &syn::File) -> Result<HashMap<String, &ItemFn>> {
    let mut defs = HashMap::new();
    for item in &file.items {
        if matches!(item, syn::Item::Use(_) | syn::Item::Struct(_)) {
            continue;
        }
        let syn::Item::Fn(f) = item else {
            return Err(err(
                item.span(),
                "未対応: トップレベルには関数のみ定義できます",
            ));
        };
        let name = validate(f)?;
        if !file.attrs.is_empty() {
            return Err(err(file.span(), "未対応の関数定義です"));
        }
        if defs.insert(name, f).is_some() {
            return Err(err(f.sig.span(), "関数名が重複しています"));
        }
    }
    Ok(defs)
}

fn validate(f: &ItemFn) -> Result<String> {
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
    {
        return Err(err(sig.span(), "未対応の関数定義です"));
    }
    if name == "main" && (!sig.inputs.is_empty() || !matches!(sig.output, ReturnType::Default)) {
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
        if let Type::Reference(r) = &*p.ty {
            referenced(r)?;
        } else {
            kind(&p.ty)?;
        }
    }

    Ok(name)
}

// A block item is visible throughout its lexical block, including in macro
// arguments parsed later. Never look it up through the dynamic caller stack.
#[derive(Default)]
pub(super) struct LocalFunctions<'a> {
    scopes: Vec<(std::ops::Range<usize>, HashMap<String, &'a ItemFn>)>,
}
impl<'a> LocalFunctions<'a> {
    pub fn collect(file: &'a syn::File, arguments: &'a [Expr]) -> Result<Self> {
        #[derive(Default)]
        struct Blocks<'a>(Vec<&'a syn::Block>);
        impl<'a> syn::visit::Visit<'a> for Blocks<'a> {
            fn visit_block(&mut self, block: &'a syn::Block) {
                self.0.push(block);
                syn::visit::visit_block(self, block)
            }
        }
        let mut blocks = Blocks::default();
        syn::visit::Visit::visit_file(&mut blocks, file);
        for expr in arguments {
            syn::visit::Visit::visit_expr(&mut blocks, expr);
        }
        let mut scopes = vec![];
        for block in blocks.0 {
            let mut defs = HashMap::new();
            for stmt in &block.stmts {
                let syn::Stmt::Item(syn::Item::Fn(f)) = stmt else {
                    continue;
                };
                let name = validate(f)?;
                if name.starts_with("__av_") || name == "main" {
                    return Err(err(f.sig.span(), "予約された関数名です"));
                }
                if defs.insert(name, f).is_some() {
                    return Err(err(f.sig.span(), "同じブロックで関数名が重複しています"));
                }
            }
            if !defs.is_empty() {
                scopes.push((block.brace_token.span.join().byte_range(), defs));
            }
        }
        Ok(Self { scopes })
    }
    pub(super) fn resolve(&self, name: &str, at: Span) -> Option<&'a ItemFn> {
        let pos = at.byte_range().start;
        self.scopes
            .iter()
            .rev()
            .filter(|(range, _)| range.contains(&pos))
            .find_map(|(_, defs)| defs.get(name).copied())
    }
}
impl Machine<'_> {
    pub fn call(&mut self, c: &syn::ExprCall) -> Result<Option<Value>> {
        let s = c.span();
        let function = ident(&c.func)?;
        let f = self
            .local_functions
            .resolve(&function, c.func.span())
            .or_else(|| self.functions.get(&function).copied())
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
        let outer = std::mem::take(&mut self.pending);
        let mut sources = Vec::new();
        let mut frame = Frame::default();
        let mut args = Vec::new();
        let mut borrowed = Vec::new();
        let mut write_back = vec![];
        let mut available = self.budget;
        for (p, e) in f.sig.inputs.iter().zip(&c.args) {
            let FnArg::Typed(p) = p else {
                return Err(err(s, "引数が不正です"));
            };
            let (name, mutable) = binding(&p.pat)?;
            let mut borrow = None;
            let (value, mutable, fixed, shape) = if let Type::Reference(t) = &*p.ty {
                let change = t.mutability.is_some();
                if !change
                    && matches!(referenced(t)?, Kind::Vector)
                    && matches!(e,Expr::Reference(r) if r.mutability.is_none()&&matches!(&*r.expr,Expr::Index(i) if matches!(*i.index,Expr::Range(_))))
                {
                    let value = self.eval(e)?;
                    if !matches!(value, Value::Array(_)) {
                        return Err(err(s, "整数列のスライスが必要です"));
                    }
                    (value, false, true, Shape::Reference)
                } else {
                    let (original, requested) = match e {
                        Expr::Reference(r) => (ident(&r.expr)?, r.mutability.is_some()),
                        Expr::Path(_)
                            if self.variable(&ident(e)?, e.span())?.shape == Shape::Reference =>
                        {
                            (ident(e)?, change)
                        }
                        _ => {
                            return Err(err(
                                e.span(),
                                "参照引数には &変数 または &mut 変数 が必要です",
                            ))
                        }
                    };
                    if change != requested {
                        return Err(err(e.span(), "参照の可変性または重複を確認してください"));
                    }

                    self.note(&original, None);
                    if let Some(f) = self.frames[self.base..]
                        .iter()
                        .rev()
                        .find(|f| f.vars.contains_key(&original))
                    {
                        borrow = Some(algovision_trace::Borrow {
                            name: original.clone(),
                            scope: f.id,
                            mutable: change,
                        });
                    }
                    let v = if change {
                        &*self.writable(&original, s)?
                    } else {
                        self.variable(&original, s)?
                    };
                    let receiver = name == "__av_self"
                        && matches!(&v.shape, Shape::Record(record) if function.starts_with(&format!("__av_{}_{}_",record.len(),record)));
                    if !(receiver || matches!(v.shape, Shape::Plain | Shape::Reference))
                        || !matches!(
                            (referenced(t)?, &v.value),
                            (Kind::Int, Value::Int(_))
                                | (Kind::Text, Value::Text(_))
                                | (Kind::Character, Value::Character(_))
                                | (Kind::Bool, Value::Bool(_))
                                | (Kind::Vector, Value::Array(_))
                        )
                    {
                        return Err(err(e.span(), "参照の型と値が異なります"));
                    }
                    let fixed = v.fixed || matches!(&*t.elem, Type::Slice(_));
                    if change {
                        write_back.push((original.clone(), name.clone()))
                    }
                    let value = v.value.clone();
                    let owner = self.frames[self.base..]
                        .iter_mut()
                        .rev()
                        .find(|f| f.vars.contains_key(&original))
                        .unwrap();
                    owner
                        .loans
                        .entry(original.clone())
                        .or_default()
                        .push(change);
                    borrowed.push(original);
                    (value, change, fixed, Shape::Reference)
                }
            } else {
                let v = self.eval(e)?;
                check(&p.ty, &v, e.span())?;
                (v, mutable, false, Shape::Plain)
            };
            let data = std::mem::take(&mut self.pending);
            let cost_inputs = flow::input_cost(&data);
            self.budget = self
                .budget
                .checked_sub(cost_inputs)
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            sources.push(algovision_trace::Argument {
                direct_binding: flow::binding_source(e).is_some(),
                cells: data.cells,
                inputs: data.inputs,
                partial: data.partial,
                borrow,
            });
            available = available
                .checked_sub(cost(&value))
                .ok_or_else(|| err(s, "引数の記録上限に達しました"))?;
            args.push((name.clone(), value.clone()));
            frame.vars.insert(
                name,
                Variable {
                    value,
                    mutable,
                    fixed,
                    shape,
                },
            );
        }
        for n in borrowed {
            let owner = self.frames[self.base..]
                .iter_mut()
                .rev()
                .find(|f| f.vars.contains_key(&n))
                .unwrap();
            owner.loans.get_mut(&n).unwrap().pop();
        }
        self.sequence += 1;
        let id = self.sequence;
        let parent = self.calls.last().copied().unwrap_or(0);
        let caller_base = self.base;
        self.base = self.frames.len();
        frame.id = id;
        self.frames.push(frame);
        self.calls.push(id);
        if self.profile.is_none() {
            self.call_blocks.insert(id, &f.block);
        }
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
        let caller_guard = self.guard.take();
        let output = &f.sig.output;
        self.block(&f.block, matches!(output, ReturnType::Type(..)))?;
        self.check_control(s)?;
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
        let frame = self
            .frames
            .pop()
            .ok_or_else(|| err(s, "関数フレームがありません"))?;
        let returned = Origin {
            step: self.events.len(),
            ..Default::default()
        };
        self.guard = caller_guard;
        self.calls.pop();
        self.base = caller_base;
        for (name, param) in write_back {
            let (value, origin) = frame.hidden_refs.get(&param).cloned().unwrap_or_else(|| {
                (
                    frame.vars[&param].value.clone(),
                    frame.versions.get(&param).map(|w| w.last),
                )
            });
            let dst = self.writable(&name, s)?;
            if dst.value != value {
                dst.value = value.clone();
                self.pending = Inputs {
                    direct_binding: true,
                    ..Default::default()
                };
                if let Some(origin) = origin {
                    self.add_origin(origin);
                }
                self.emit(s, Action::VariableChanged { name, value })?;
            }
        }
        self.pending = outer;
        if result.is_some() {
            self.add_origin(returned);
        }
        Ok(result)
    }
}
