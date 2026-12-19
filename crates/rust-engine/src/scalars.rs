use super::*;

#[derive(Clone, Copy)]
pub(super) struct IntType {
    bits: u32,
    signed: bool,
}
impl IntType {
    pub(super) fn named(name: &str) -> Option<Self> {
        let (bits, signed) = match name {
            "usize" | "u64" | "Usize1" => (64, false),
            "isize" | "i64" => (64, true),
            "u8" | "Bytes" | "marker::Bytes" | "proconio::marker::Bytes" => (8, false),
            "i8" => (8, true),
            "u16" => (16, false),
            "i16" => (16, true),
            "u32" => (32, false),
            "i32" => (32, true),
            "i128" => (128, true),
            "u128" => (128, false),
            _ => return None,
        };
        Some(Self { bits, signed })
    }
    pub(super) fn name(self) -> String {
        format!("{}{}", if self.signed { 'i' } else { 'u' }, self.bits)
    }
    pub(super) fn limits(self) -> (i128, i128) {
        if self.bits == 128 {
            return (if self.signed { i128::MIN } else { 0 }, i128::MAX);
        }
        let end = 1i128 << (self.bits - u32::from(self.signed));
        (if self.signed { -end } else { 0 }, end - 1)
    }
    pub(super) fn parse_radix(self, text: &str, radix: u32, s: Span) -> Result<Option<i128>> {
        let (lo, hi) = self.limits();
        let out_of_range = || err(s, "整数の実行範囲を超えました");
        let parsed = if self.signed {
            i128::from_str_radix(text, radix)
                .ok()
                .filter(|x| (lo..=hi).contains(x))
        } else {
            u128::from_str_radix(text, radix)
                .ok()
                .filter(|&x| self.bits == 128 || x <= hi as u128)
                .map(|x| i128::try_from(x).map_err(|_| out_of_range()))
                .transpose()?
        };
        if parsed.is_some_and(|v| !(MIN_INT..=MAX_INT).contains(&v)) {
            return Err(out_of_range());
        }
        Ok(parsed)
    }
    pub(super) fn mask(self, v: i128) -> u128 {
        (v as u128) & (u128::MAX >> (128 - self.bits))
    }
}

pub(super) fn binding_hint(t: &syn::Type) -> Option<String> {
    if let syn::Type::Slice(a) = t {
        return binding_hint(&a.elem);
    }
    if let syn::Type::Reference(a) = t {
        return binding_hint(&a.elem);
    }
    if let syn::Type::Array(a) = t {
        return binding_hint(&a.elem);
    }
    if let syn::Type::Path(p) = t {
        let seg = p.path.segments.last()?;
        if matches!(seg.ident.to_string().as_str(), "Result" | "Option") {
            if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
                if let Some(syn::GenericArgument::Type(syn::Type::Path(item))) = args.args.first() {
                    let name = item.path.get_ident()?.to_string();
                    if IntType::named(&name).is_some() {
                        return Some(name);
                    }
                }
            }
        }
    }
    stdio::type_name(t)
}
// A collection constructor needs its container name for collect(), while
// subsequent element operations need the width of its type argument.
pub(super) fn declared_integer(t: &syn::Type) -> Option<IntType> {
    if let syn::Type::Reference(r) = t {
        return declared_integer(&r.elem);
    }
    if let syn::Type::Path(p) = t {
        let seg = p.path.segments.last()?;
        if seg.ident == "VecDeque" {
            if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
                if let Some(syn::GenericArgument::Type(item)) = args.args.first() {
                    return IntType::named(&stdio::type_name(item)?);
                }
            }
        }
    }
    IntType::named(&binding_hint(t)?)
}
pub(super) fn tuple_annotation(t: &syn::Type) -> Option<Vec<Option<IntType>>> {
    let syn::Type::Tuple(t) = t else { return None };
    Some(
        t.elems
            .iter()
            .map(|ty| binding_hint(ty).as_deref().and_then(IntType::named))
            .collect(),
    )
}
pub(super) fn error_hint(t: &syn::Type) -> Option<IntType> {
    let syn::Type::Path(p) = t else { return None };
    let seg = p.path.segments.last()?;
    if seg.ident != "Result" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else {
        return None;
    };
    let syn::GenericArgument::Type(t) = args.args.get(1)? else {
        return None;
    };
    IntType::named(&stdio::type_name(t)?)
}
impl Machine<'_> {
    pub(super) fn error_type(&self, e: &Expr) -> Option<IntType> {
        match e {
            Expr::Path(_) => {
                let n = ident(e).ok()?;
                self.frames[self.base..]
                    .iter()
                    .rev()
                    .find(|f| f.vars.contains_key(&n))?
                    .error_types
                    .get(&n)
                    .copied()
            }
            Expr::Paren(p) => self.error_type(&p.expr),
            Expr::MethodCall(m) if m.method == "ok_or" => self.number_type(m.args.first()?),
            Expr::MethodCall(m)
                if m.method == "map" || m.method == "clone" || m.method == "and_then" =>
            {
                self.error_type(&m.receiver)
            }
            Expr::MethodCall(m) if m.method == "map_err" => self.frames[self.base]
                .branch_types
                .get(&m.span().byte_range())
                .copied(),
            Expr::Call(c) => {
                let n = ident(&c.func).ok()?;
                if n == "Err" {
                    return self.number_type(c.args.first()?);
                }
                if let Some(owner) = self.callable_owner(&n, c.func.span()) {
                    let closure = owner.closures.get(&n)?;
                    if let syn::ReturnType::Type(_, ty) = &closure.expr.output {
                        return error_hint(ty);
                    }
                    return None;
                }
                let f = self
                    .local_functions
                    .resolve(&n, c.func.span())
                    .or_else(|| self.functions.get(&n).copied())?;
                if let syn::ReturnType::Type(_, ty) = &f.sig.output {
                    error_hint(ty)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    pub(super) fn return_value(&mut self, e: &Expr) -> Result<(Value, Shape)> {
        let frame = &self.frames[self.base];
        if let Some(types) = frame.return_tuple.clone() {
            return self.local_tuple(e, Some(&types));
        }
        let hint = frame.return_type.map(IntType::name);
        let map_return = frame.map_return;
        let (value, mut shape) = self.typed_initializer(e, hint.as_deref(), frame.return_error)?;
        if let Some(span) = map_return {
            self.preserve_mapped_binding(e, &mut shape);
            self.retain_branch_type(span, e);
        }
        Ok((value, shape))
    }
    pub(super) fn preserve_mapped_binding(&self, mut e: &Expr, shape: &mut Shape) {
        while let Expr::Paren(p) = e {
            e = &p.expr;
        }
        if ident(e)
            .and_then(|name| self.variable(&name, e.span()))
            .is_ok_and(|v| v.shape == Shape::Reference)
        {
            *shape = Shape::Reference;
        }
    }
    pub(super) fn typed_initializer(
        &mut self,
        e: &Expr,
        hint: Option<&str>,
        error: Option<IntType>,
    ) -> Result<(Value, Shape)> {
        let prev = std::mem::replace(&mut self.frames[self.base].expected_error, error);
        let value = self.initializer_with_hint(e, hint);
        self.frames[self.base].expected_error = prev;
        value
    }
    fn block_type(&self, block: &syn::Block) -> Option<IntType> {
        if let syn::Stmt::Expr(e, None) = block.stmts.last()? {
            self.number_type(e)
        } else {
            None
        }
    }
    pub(super) fn retain_branch_type(&mut self, s: Span, tail: &Expr) {
        if let Some(ty) = self.number_type(tail) {
            self.frames[self.base]
                .branch_types
                .insert(s.byte_range(), ty);
        }
    }
    pub(super) fn tuple_widths(&self, e: &Expr) -> Option<Vec<Option<IntType>>> {
        match e {
            Expr::Tuple(t) => Some(t.elems.iter().map(|v| self.number_type(v)).collect()),
            Expr::MethodCall(m) if m.method == "counts" => {
                Some(vec![self.number_type(&m.receiver), IntType::named("usize")])
            }
            Expr::MethodCall(m)
                if matches!(
                    m.method.to_string().as_str(),
                    "into_iter" | "iter" | "clone" | "rev"
                ) =>
            {
                self.tuple_widths(&m.receiver)
            }
            Expr::Paren(p) => self.tuple_widths(&p.expr),
            Expr::Reference(r) => self.tuple_widths(&r.expr),
            Expr::Path(_) => {
                let name = ident(e).ok()?;
                self.frames[self.base..]
                    .iter()
                    .rev()
                    .find(|f| f.vars.contains_key(&name))?
                    .tuple_types
                    .get(&name)
                    .cloned()
            }
            Expr::Call(c) => {
                let n = ident(&c.func).ok()?;
                if let Some(owner) = self.callable_owner(&n, c.func.span()) {
                    let closure = owner.closures.get(&n)?;
                    if let syn::ReturnType::Type(_, ty) = &closure.expr.output {
                        return tuple_annotation(ty);
                    }
                    return None;
                }
                let f = self
                    .local_functions
                    .resolve(&n, c.func.span())
                    .or_else(|| self.functions.get(&n).copied())?;
                if let syn::ReturnType::Type(_, ty) = &f.sig.output {
                    tuple_annotation(ty)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    pub(super) fn element_hint(&mut self, name: &str, arg: &Expr) -> Option<String> {
        let known = self.number_type(arg);
        let f = self.frames[self.base..]
            .iter_mut()
            .rev()
            .find(|f| f.vars.contains_key(name))?;
        if let Some(ty) = known {
            f.integer_types.entry(name.to_owned()).or_insert(ty);
        }
        f.integer_types.get(name).copied().map(IntType::name)
    }
    pub(super) fn number_type(&self, e: &Expr) -> Option<IntType> {
        match e {
            Expr::Path(p) => {
                if let Some(id) = p.path.get_ident() {
                    let name = id.to_string();
                    match self.frames[self.base..]
                        .iter()
                        .rev()
                        .find(|f| f.vars.contains_key(&name))
                    {
                        Some(f) => f.integer_types.get(&name).copied(),
                        None => match self.enclosing_constant(&name, id.span()) {
                            Some(f) => f.integer_types.get(&name).copied(),
                            None => self.constant_types.get(&name).copied(),
                        },
                    }
                } else {
                    if let Some(name) = input::path(&p.path).strip_prefix("crate::") {
                        return self.constant_types.get(name).copied();
                    }
                    IntType::named(&p.path.segments.iter().rev().nth(1)?.ident.to_string())
                }
            }
            Expr::Lit(l) => match &l.lit {
                syn::Lit::Byte(_) => IntType::named("u8"),
                syn::Lit::Int(i) => IntType::named(i.suffix()),
                _ => None,
            },
            Expr::If(branch) => self.frames[self.base]
                .branch_types
                .get(&e.span().byte_range())
                .copied()
                .or_else(|| self.block_type(&branch.then_branch))
                .or_else(|| self.number_type(&branch.else_branch.as_ref()?.1)),
            Expr::Match(m) => self.frames[self.base]
                .branch_types
                .get(&e.span().byte_range())
                .copied()
                .or_else(|| m.arms.iter().find_map(|a| self.number_type(&a.body))),
            Expr::Block(b) => self.frames[self.base]
                .branch_types
                .get(&b.span().byte_range())
                .copied()
                .or_else(|| self.block_type(&b.block)),
            Expr::Macro(m) if m.mac.path.is_ident("vec") => {
                let g =
                    proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, m.mac.tokens.clone());
                let row = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(g).into()).ok()?;
                self.number_type(&row)
            }
            Expr::Array(a) => a.elems.iter().find_map(|v| self.number_type(v)),
            Expr::Repeat(a) => self.number_type(&a.expr),
            Expr::Group(g) => self.number_type(&g.expr),
            Expr::Cast(c) => IntType::named(&stdio::type_name(&c.ty)?),
            Expr::Reference(r) => self.number_type(&r.expr),
            Expr::Call(c) => {
                if let Expr::Path(p) = &*c.func {
                    if let Some(ty) = input::path(&p.path).strip_suffix("::from_str_radix") {
                        return IntType::named(ty);
                    }
                }
                let name = ident(&c.func).ok()?;
                if matches!(name.as_str(), "Some" | "Ok") {
                    return self.number_type(c.args.first()?);
                }
                if let Some(owner) = self.callable_owner(&name, c.func.span()) {
                    let closure = owner.closures.get(&name)?;
                    if let syn::ReturnType::Type(_, ty) = &closure.expr.output {
                        return declared_integer(ty);
                    }
                    return self.frames[self.base]
                        .branch_types
                        .get(&c.span().byte_range())
                        .copied();
                }
                let f = self
                    .local_functions
                    .resolve(&name, c.func.span())
                    .or_else(|| self.functions.get(&name).copied())?;
                if let syn::ReturnType::Type(_, t) = &f.sig.output {
                    declared_integer(t)
                } else {
                    None
                }
            }
            Expr::Field(f) => {
                let syn::Member::Unnamed(k) = &f.member else {
                    let syn::Member::Named(id) = &f.member else {
                        return None;
                    };
                    // Rows and recursive links keep the same field declarations as
                    // their root record. Never evaluate an index during inference.
                    let mut base = &*f.base;
                    loop {
                        base = match base {
                            Expr::Index(i) => &i.expr,
                            Expr::Field(field) => &field.base,
                            Expr::MethodCall(m) => &m.receiver,
                            _ => break,
                        };
                    }
                    let shape = &self.variable(&ident(base).ok()?, base.span()).ok()?.shape;
                    let (Shape::Record(ty) | Shape::Rows(ty) | Shape::Tree(ty)) = shape else {
                        return None;
                    };
                    let i = self.records.get(ty)?.iter().position(|n| id == n)?;
                    return self.record_types.get(ty)?.get(i).copied().flatten();
                };
                self.tuple_widths(&f.base)?
                    .get(k.index as usize)
                    .copied()
                    .flatten()
            }
            Expr::Index(i) if matches!(&*i.expr,Expr::Path(p) if p.path.is_ident("__av_self")) => {
                let Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(index),
                    ..
                }) = &*i.index
                else {
                    return None;
                };
                self.tuple_widths(&i.expr)?
                    .get(index.base10_parse::<usize>().ok()?)
                    .copied()
                    .flatten()
            }
            Expr::Index(i) => self.number_type(&i.expr),
            Expr::Range(r) => r
                .start
                .as_ref()
                .and_then(|e| self.number_type(e))
                .or_else(|| r.end.as_ref().and_then(|e| self.number_type(e))),
            Expr::Paren(p) => self.number_type(&p.expr),
            Expr::Unary(u) => self.number_type(&u.expr),
            Expr::Binary(b) if matches!(b.op, syn::BinOp::Shl(_) | syn::BinOp::Shr(_)) => {
                self.number_type(&b.left)
            }
            Expr::Binary(b) => self
                .number_type(&b.left)
                .or_else(|| self.number_type(&b.right)),
            Expr::MethodCall(m) => match m.method.to_string().as_str() {
                "len" | "count" | "counts" | "lower_bound" | "upper_bound" => {
                    IntType::named("usize")
                }
                "err" | "unwrap_err" => self.error_type(&m.receiver),
                "iter" | "into_iter" | "enumerate" | "skip" | "take" | "step_by" | "rev"
                | "split_off" | "iter_mut" | "to_vec" | "as_slice" | "windows" | "filter"
                | "take_while" | "skip_while" | "flatten" | "sorted" | "unique" | "dedup"
                | "permutations" | "combinations" => self.number_type(&m.receiver),
                "min" | "max" if m.args.len() == 1 => self
                    .number_type(&m.receiver)
                    .or_else(|| self.number_type(&m.args[0])),
                "collect" | "collect_vec" | "sum" | "product" | "reduce" | "fold" | "min"
                | "max" => stdio::generic(m)
                    .as_deref()
                    .and_then(IntType::named)
                    .or_else(|| {
                        self.frames[self.base]
                            .branch_types
                            .get(&m.span().byte_range())
                            .copied()
                    })
                    .or_else(|| {
                        if m.method == "fold" {
                            self.number_type(m.args.first()?)
                        } else {
                            self.number_type(&m.receiver)
                        }
                    }),
                "map" | "filter_map" | "and_then" => {
                    if let Some(ty) = self.frames[self.base]
                        .branch_types
                        .get(&m.span().byte_range())
                    {
                        return Some(*ty);
                    }
                    if let Expr::Closure(c) = m.args.first()? {
                        self.frames[self.base]
                            .branch_types
                            .get(&c.span().byte_range())
                            .copied()
                            .or_else(|| self.number_type(&c.body))
                    } else {
                        None
                    }
                }
                "val" | "inv" => match self.record_call(m) {
                    Some(call) => self.number_type(&Expr::Call(call)),
                    None if m.method == "val" => IntType::named("u32"),
                    None => None,
                },
                "count_ones" | "to_digit" => IntType::named("u32"),
                "abs_diff" => self
                    .number_type(&m.receiver)
                    .or_else(|| self.number_type(m.args.first()?))
                    .map(|mut t| {
                        t.signed = false;
                        t
                    }),
                "bytes" | "as_bytes" => IntType::named("u8"),
                "wrapping_add" | "wrapping_sub" | "saturating_sub" | "saturating_add"
                | "saturating_mul" | "div_euclid" | "rem_euclid" => self
                    .number_type(&m.receiver)
                    .or_else(|| self.number_type(m.args.first()?)),
                "checked_pow" | "abs" | "pow" | "unwrap" | "unwrap_or_default" | "ok"
                | "expect" | "clone" | "copied" | "cloned" | "get" | "last" | "first" | "find"
                | "remove" | "front" | "back" | "ok_or" | "map_err" | "nth" | "next" | "pop"
                | "pop_front" | "pop_back" => self.number_type(&m.receiver),
                "unwrap_or" => self
                    .number_type(&m.receiver)
                    .or_else(|| self.number_type(m.args.first()?)),
                "parse" => IntType::named(&stdio::generic(m)?),
                _ => None,
            },
            _ => None,
        }
    }
    fn text_argument(&mut self, e: &Expr, allow_char: bool) -> Result<String> {
        let e = match e {
            Expr::Reference(r) if r.mutability.is_none() => &*r.expr,
            _ => e,
        };
        match self.eval(e)? {
            Value::Text(t) => Ok(t),
            Value::Character(c) if allow_char => Ok(c.to_string()),
            _ => Err(err(e.span(), "文字列が必要です")),
        }
    }
    pub(super) fn scalar_method(
        &mut self,
        m: &syn::ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let name = m.method.to_string();
        let op = name.as_str();
        let recv = &*m.receiver;
        let case_method = matches!(
            op,
            "is_uppercase"
                | "is_lowercase"
                | "is_ascii_lowercase"
                | "is_ascii_uppercase"
                | "to_ascii_lowercase"
                | "to_ascii_uppercase"
                | "to_uppercase"
                | "to_lowercase"
        );
        let arithmetic = matches!(
            op,
            "saturating_sub"
                | "wrapping_add"
                | "wrapping_sub"
                | "saturating_add"
                | "saturating_mul"
                | "checked_pow"
                | "div_euclid"
                | "rem_euclid"
        );
        let case_next = matches!(recv,Expr::MethodCall(c) if c.args.is_empty()&&(c.method=="to_lowercase"||c.method=="to_uppercase"));
        let unary = matches!(op, "count_ones" | "is_negative" | "is_positive");
        let v = match (op, m.args.len()) {
            ("as_str", 0) => Value::Text(self.text_argument(recv, false)?),
            ("replace", 2) => {
                let text = self.text_argument(recv, false)?;
                let from = self.text_argument(&m.args[0], true)?;
                let to = self.text_argument(&m.args[1], false)?;
                let n = text.matches(&from).count();
                let size = (text.len() - n * from.len()).saturating_add(n.saturating_mul(to.len()));
                if size > if self.profile.is_some() { 1024 * 1024 } else { MAX_STDIN } {
                    return Err(err(s, "置換後の文字列が長すぎます"));
                }
                Value::Text(text.replace(&from, &to))
            }
            ("next", 0) if case_next => {
                let Expr::MethodCall(c) = recv else { unreachable!() };
                let Value::Character(ch) = self.eval(&c.receiver)? else {
                    return Err(err(s, "文字が必要です"));
                };
                let first = if c.method == "to_lowercase" {
                    ch.to_lowercase().next()
                } else {
                    ch.to_uppercase().next()
                };
                if let Some(dest) = shape {
                    *dest = Shape::CharOption;
                }
                Value::Optional(first.map(|ch| ch as i128))
            }
            (_, 0) if case_method => match (op, self.eval(recv)?) {
                ("is_lowercase", Value::Character(c)) => Value::Bool(c.is_lowercase()),
                ("is_uppercase", Value::Character(c)) => Value::Bool(c.is_uppercase()),
                ("is_ascii_lowercase", Value::Character(c)) => Value::Bool(c.is_ascii_lowercase()),
                ("is_ascii_uppercase", Value::Character(c)) => Value::Bool(c.is_ascii_uppercase()),
                ("to_ascii_lowercase", Value::Character(c)) => Value::Character(c.to_ascii_lowercase()),
                ("to_ascii_uppercase", Value::Character(c)) => Value::Character(c.to_ascii_uppercase()),
                ("to_ascii_lowercase", Value::Text(t)) => Value::Text(t.to_ascii_lowercase()),
                ("to_ascii_uppercase", Value::Text(t)) => Value::Text(t.to_ascii_uppercase()),
                ("to_lowercase",Value::Character(c))=>Value::Text(c.to_lowercase().collect()),
 ("to_uppercase",Value::Character(c))=>Value::Text(c.to_uppercase().collect()),
 ("to_lowercase", Value::Text(t)) => self.checked_text(t.to_lowercase(), s)?,
                ("to_uppercase", Value::Text(t)) => self.checked_text(t.to_uppercase(), s)?,
                _ => return Err(err(s, format!("{op} の対象を確認してください。文字の Unicode 変換には .next() を指定してください"))),
            },
            ("parse", 0) => {
                let t = stdio::generic(m);
                let Some(ty) = IntType::named(t.as_deref().or(hint).unwrap_or("i64")) else {
                    return Err(err(s, "parse の整数型を指定してください"));
                };
                let text = self.text_value(recv)?;
                Value::Outcome(ty.parse_radix(&text,10,s)?.ok_or(0))
            }
            (_, n) if (n == 0 && unary) || (n == 1 && arithmetic) => {
                let expected=self.number_type(recv)
                  .or_else(||if arithmetic{hint.and_then(IntType::named)}else{None})
                  .or_else(||if arithmetic && op!="checked_pow" {self.number_type(m.args.first()?)}else{None});
                let inferred=expected.map(IntType::name);
                let x=eval::int(self.eval_with_hint(recv,inferred.as_deref())?,recv.span())?;
                let ty=expected.unwrap_or(IntType{bits:64,signed:x<0});
                let (lo, hi) = ty.limits();
                if !(lo..=hi).contains(&x) {
                    return Err(err(s, "整数型の範囲外です"));
                }
                let y=if let Some(arg)=m.args.first(){
 let expected=if op=="checked_pow"{Some("u32")}else{inferred.as_deref()};
 eval::int(self.eval_with_hint(arg,expected)?,arg.span())?
}else{0};
                if !matches!(op,"checked_pow"|"wrapping_add"|"wrapping_sub") && !(lo..=hi).contains(&y) {
                    return Err(err(s, "整数型の範囲外です"));
                }
                let n = match op {
                    "is_negative" => return Ok(Some(Value::Bool(x < 0))),
                    "is_positive" => return Ok(Some(Value::Bool(x > 0))),
                    "count_ones" => i128::from(ty.mask(x).count_ones()),
                    "wrapping_add"|"wrapping_sub"=>{
 if ty.bits>64{return Err(err(s,"wrapping 演算は64ビットまでです"))}
 let z=if op=="wrapping_add"{x+y}else{x-y};
 (z-lo).rem_euclid(hi-lo+1)+lo
 },
                    "saturating_sub" => x.saturating_sub(y).clamp(lo, hi),
                    "saturating_add" => x.saturating_add(y).clamp(lo, hi),
                    "saturating_mul" => x.saturating_mul(y).clamp(lo, hi),
                    "checked_pow" => {
                        let pow = u32::try_from(y).map_err(|_| err(s, "指数は u32 が必要です"))?;
                        let result = x.checked_pow(pow).filter(|n| (lo..=hi).contains(n));
                        if result.is_some_and(|v| !(MIN_INT..=MAX_INT).contains(&v)) {
                            return Err(err(s, "整数の実行範囲を超えました"));
                        }
                        return Ok(Some(Value::Optional(result)));
                    }
                    "div_euclid" | "rem_euclid" if y == 0 => return Err(err(s, "0 で除算できません")),
                    "div_euclid" | "rem_euclid" if ty.signed && x == lo && y == -1 => return Err(err(s,"整数の範囲超過です")),
                    "div_euclid" => x.div_euclid(y),
                    _ => x.rem_euclid(y),
                };
                if !(MIN_INT..=MAX_INT).contains(&n) || !(lo..=hi).contains(&n) {
                    return Err(err(s, "整数の範囲超過です"));
                }
                Value::Int(n)
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }
}
