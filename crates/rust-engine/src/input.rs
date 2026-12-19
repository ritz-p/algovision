//! Read contest input as data. No crate loading, expansion to code, or OS input.
use super::*;
use std::sync::Arc;
use syn::{
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    Token, Type, UseTree,
};

#[derive(Clone, PartialEq)]
pub(super) struct Cursor {
    data: Arc<str>,
    offset: usize,
    ascii: bool,
    base: Option<usize>,
    span: Option<[usize; 2]>,
}
impl Cursor {
    pub fn new(s: &str, ascii: bool) -> Self {
        Self {
            data: s.into(),
            offset: 0,
            ascii,
            base: Some(0),
            span: None,
        }
    }
    pub fn split(text: &str, ascii: bool, base: Option<usize>) -> Self {
        Self {
            base,
            ..Self::new(text, ascii)
        }
    }
    pub fn take_span(&mut self) -> Option<[usize; 2]> {
        self.span.take()
    }
    pub fn include(&mut self, span: Option<[usize; 2]>) {
        if let Some([a, b]) = span {
            self.span = Some(self.span.map_or([a, b], |[x, y]| [x.min(a), y.max(b)]));
        }
    }
    pub fn start_of(&self, text: &str, end: usize) -> Option<usize> {
        let start = end.checked_sub(text.len())?;
        (self.data.get(start..end) == Some(text)).then_some(start)
    }
    pub fn read(&mut self, line: bool) -> String {
        let rest = &self.data[self.offset..];
        let end = if line {
            rest.find('\n').map(|i| i + 1).unwrap_or(rest.len())
        } else {
            rest.len()
        };
        if end > 0 {
            self.span = Some([self.offset, self.offset + end]);
        }
        self.offset += end;
        rest[..end].to_owned()
    }
    pub fn word(&mut self) -> Option<&str> {
        let sep = |c: char| {
            if self.ascii {
                c.is_ascii_whitespace()
            } else {
                c.is_whitespace()
            }
        };
        let rest = self.data[self.offset..].trim_start_matches(sep);
        let end = rest.find(sep).unwrap_or(rest.len());
        self.offset = self.data.len() - rest.len() + end;
        if end == 0 {
            return None;
        }
        if let Some(base) = self.base {
            let to = base + self.offset;
            self.span = Some([self.span.map_or(to - end, |r| r[0]), to]);
        }
        Some(&rest[..end])
    }
}
pub fn path(p: &syn::Path) -> String {
    p.segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}
pub fn macro_path(p: &syn::Path) -> bool {
    p.is_ident("input") || path(p) == "proconio::input"
}
pub fn allowed(tree: &UseTree) -> bool {
    fn visit(t: &UseTree, base: &str) -> bool {
        match t {
            UseTree::Path(p) => visit(&p.tree, &format!("{base}{}::", p.ident)),
            UseTree::Group(g) => !g.items.is_empty() && g.items.iter().all(|x| visit(x, base)),
            UseTree::Rename(r) => {
                matches!(base, "ac_library::modint::" | "ac_library::")
                    && r.ident == "ModInt998244353"
            }
            UseTree::Name(n) => matches!(
                format!("{base}{}", n.ident).as_str(),
                "std::io"
                    | "std::io::self"
                    | "std::cmp"
                    | "std::cmp::Reverse"
                    | "std::cmp::min"
                    | "std::cmp::max"
                    | "std::iter::FromIterator"
                    | "std::iter::Iterator"
                    | "std::usize"
                    | "std::isize"
                    | "std::vec"
                    | "std::f64::consts::PI"
                    | "core::f64"
                    | "std::convert::TryInto"
                    | "std::mem::swap"
                    | "std::char::from_digit"
                    | "std::collections::HashSet"
                    | "std::collections::BTreeSet"
                    | "std::collections::HashMap"
                    | "std::collections::BTreeMap"
                    | "std::collections::BinaryHeap"
                    | "std::collections::VecDeque"
                    | "itertools::Itertools"
                    | "superslice::Ext"
                    | "ac_library::modint::ModInt998244353"
                    | "ac_library::ModInt998244353"
                    | "petgraph::unionfind::UnionFind"
                    | "proconio::marker"
                    | "std::io::stdin"
                    | "std::io::Read"
                    | "std::io::BufRead"
                    | "proconio::input"
                    | "proconio::marker::Chars"
                    | "proconio::marker::Bytes"
                    | "proconio::marker::Usize1"
                    | "proconio::marker::Isize1"
            ),
            UseTree::Glob(_) => matches!(
                base,
                "std::io::"
                    | "superslice::"
                    | "proconio::marker::"
                    | "proconio::"
                    | "std::cmp::"
                    | "std::collections::"
            ),
        }
    }
    visit(tree, "")
}
pub fn scalar(word: &str, ty: &str, s: Span) -> Result<Value> {
    let failure = || {
        err(
            s,
            format!(
                "標準入力の「{}」を {ty} として読めません",
                word.chars().take(32).collect::<String>()
            ),
        )
    };
    let ty = ty
        .strip_prefix("proconio::marker::")
        .or_else(|| ty.strip_prefix("marker::"))
        .unwrap_or(ty);
    match ty {
        "String" => return Ok(Value::Text(word.to_string())),
        "char" => return word.parse().map(Value::Character).map_err(|_| failure()),
        "f64" => return numeric::float(word.parse().map_err(|_| failure())?, s),
        "bool" => return word.parse().map(Value::Bool).map_err(|_| failure()),
        "Chars" | "Bytes" => {
            let values: Vec<i128> = if ty == "Chars" {
                word.chars().map(|c| c as i128).collect()
            } else {
                word.bytes().map(i128::from).collect()
            };
            if values.len() > MAX_ARRAY {
                return Err(err(s, "標準入力の文字列が 8,192 要素を超えました"));
            }
            return Ok(Value::Array(values));
        }
        _ => (),
    }
    let n = word.parse::<i128>().map_err(|_| failure())?;
    let ok = match ty {
        "usize" | "u64" | "u128" | "Usize1" => !word.starts_with('-'),
        "u8" => word.parse::<u8>().is_ok(),
        "u16" => word.parse::<u16>().is_ok(),
        "u32" => word.parse::<u32>().is_ok(),
        "i8" => i8::try_from(n).is_ok(),
        "i16" => i16::try_from(n).is_ok(),
        "i32" => i32::try_from(n).is_ok(),
        "isize" | "i64" | "i128" | "Isize1" => i64::try_from(n).is_ok(),
        _ => return Err(err(s, format!("未対応の入力型です　{ty}"))),
    };
    if !ok || n.unsigned_abs() > MAX_INT as u128 {
        return Err(failure());
    }
    if ty == "Usize1" && n == 0 {
        return Err(err(s, "標準入力の Usize1 には 1 以上を指定してください"));
    }
    let value = n - i128::from(matches!(ty, "Usize1" | "Isize1"));
    if value < MIN_INT {
        return Err(failure());
    }
    Ok(Value::Int(value))
}
pub(super) struct Field {
    parts: Vec<Field>,
    mutable: bool,
    pub(super) name: syn::Ident,
    ty: Type,
}
impl Parse for Field {
    fn parse(p: ParseStream) -> syn::Result<Self> {
        let mutable = p.parse::<Option<Token![mut]>>()?.is_some();
        let pat = p.call(Pat::parse_single)?;
        p.parse::<Token![:]>()?;
        let ty = p.parse()?;
        fn field(pat: Pat, ty: Type, mutable: bool) -> syn::Result<Field> {
            let placeholder = syn::Ident::new("_", pat.span());
            let (name, mutable, parts) = match pat {
                Pat::Ident(p) if p.by_ref.is_none() && p.subpat.is_none() => {
                    (p.ident, mutable || p.mutability.is_some(), vec![])
                }
                Pat::Wild(_) => (placeholder, false, vec![]),
                Pat::Tuple(t) if !mutable => {
                    let Type::Tuple(types) = &ty else {
                        return Err(syn::Error::new(t.span(), "タプル型が必要です"));
                    };
                    if t.elems.len() != types.elems.len() {
                        return Err(syn::Error::new(t.span(), "タプルの要素数が一致しません"));
                    }
                    (
                        placeholder,
                        false,
                        t.elems
                            .into_iter()
                            .zip(&types.elems)
                            .map(|(p, t)| field(p, t.clone(), false))
                            .collect::<syn::Result<_>>()?,
                    )
                }
                _ => {
                    return Err(syn::Error::new(
                        pat.span(),
                        "変数、_ またはタプルが必要です",
                    ))
                }
            };
            Ok(Field {
                parts,
                name,
                mutable,
                ty,
            })
        }
        field(pat, ty, mutable)
    }
}
pub(super) fn fields(m: &syn::Macro) -> syn::Result<Punctuated<Field, Token![,]>> {
    let fields = m.parse_body_with(Punctuated::<Field, Token![,]>::parse_terminated)?;
    let mut stack: Vec<_> = fields.into_iter().rev().collect();
    let mut result = Punctuated::new();
    while let Some(f) = stack.pop() {
        if f.parts.is_empty() {
            result.push(f)
        } else {
            stack.extend(f.parts.into_iter().rev());
        }
    }
    Ok(result)
}
impl Machine<'_> {
    pub fn input_macro(&mut self, m: &syn::Macro) -> Result<()> {
        for f in fields(m).map_err(syntax)? {
            self.pending = Inputs::default();
            let s = f.name.span();
            let ty = &f.ty;
            let mut budget = self.array_limit();
            let (value, shape) = self.input_field(ty, 0, &mut budget).map_err(|mut error| {
                error.message = format!("{}　{}", f.name, error.message);
                error
            })?;
            let name = f.name.to_string();
            if name == "_" {
                self.stdin.take_span();
                continue;
            }
            self.bind_local(
                name.clone(),
                Variable {
                    value,
                    shape,
                    mutable: f.mutable,
                    fixed: false,
                },
                s,
            )?;
            if let Some(kind) = scalars::binding_hint(ty)
                .as_deref()
                .and_then(scalars::IntType::named)
            {
                self.frames
                    .last_mut()
                    .unwrap()
                    .integer_types
                    .insert(name, kind);
            }
        }
        Ok(())
    }
    fn input_field(
        &mut self,
        t: &Type,
        level: usize,
        budget: &mut usize,
    ) -> Result<(Value, Shape)> {
        let s = t.span();
        if level > 2 {
            return Err(err(s, "標準入力は二次元までです"));
        }
        if level == 0 {
            if let Type::Array(first) = t {
                if let Type::Array(second) = &*first.elem {
                    if let Type::Array(third) = &*second.elem {
                        let depth = self.index(&first.len)?;
                        let rows = self.index(&second.len)?;
                        let cols = self.index(&third.len)?;
                        let width = rows
                            .checked_mul(cols)
                            .filter(|&x| x > 0 && x <= self.array_limit())
                            .ok_or_else(|| err(s, "三次元配列の行数・列数を確認してください"))?;
                        if depth > self.array_limit() / width
                            || !matches!(&*third.elem, Type::Path(_))
                        {
                            return Err(err(s, "三次元整数配列の要素数または型を確認してください"));
                        }
                        let mut data = Vec::with_capacity(depth * width);
                        for _ in 0..depth * width {
                            let (Value::Int(v), _) = self.input_field(&third.elem, 1, budget)?
                            else {
                                return Err(err(s, "三次元配列の要素は整数にしてください"));
                            };
                            data.push(v);
                        }
                        return Ok((
                            Value::Matrix { data, cols: width },
                            Shape::Cube(rows, cols, false),
                        ));
                    }
                }
            }
        }
        let value = match t {
            Type::Path(p) => {
                *budget = budget.checked_sub(1).ok_or_else(|| {
                    err(
                        s,
                        format!("標準入力は配列ごとに {} 要素までです", self.array_limit()),
                    )
                })?;
                let token = self
                    .stdin
                    .word()
                    .ok_or_else(|| err(s, "標準入力が不足しています"))?;
                scalar(token, &path(&p.path), s)?
            }
            Type::Tuple(tuple) => {
                if tuple.elems.is_empty() || tuple.elems.len() > 64 {
                    return Err(err(s, "整数タプルは 1 ～ 64 個です"));
                }
                let mut values = vec![];
                for ty in &tuple.elems {
                    let (v, _) = self.input_field(ty, level + 1, budget)?;
                    values.push(v);
                }
                return composite::tuple(values, s);
            }
            Type::Array(_) | Type::Slice(_) => {
                if level >= 2 {
                    return Err(err(s, "二次元を超える配列です"));
                }
                let (count, ty) = if let Type::Array(a) = t {
                    (self.index(&a.len)?, &*a.elem)
                } else if let Type::Slice(a) = t {
                    let size = self
                        .stdin
                        .word()
                        .and_then(|w| w.parse().ok())
                        .ok_or_else(|| err(s, "標準入力に配列長が必要です"))?;
                    (size, &*a.elem)
                } else {
                    unreachable!()
                };
                if count > self.array_limit() {
                    return Err(err(
                        s,
                        format!("配列の長さは {} 以内にしてください", self.array_limit()),
                    ));
                }
                let mixed = matches!(ty, Type::Tuple(t) if t.elems.iter().any(|ty|matches!(ty,Type::Path(p) if matches!(path(&p.path).as_str(),"String"|"char"|"f64"|"bool"))));
                if mixed || matches!(ty,Type::Path(p) if p.path.is_ident("f64")) {
                    let mut items = vec![];
                    for _ in 0..count {
                        items.push(self.input_field(ty, level + 1, budget)?.0);
                    }
                    return Ok((composite::group(Form::Vector, items), Shape::Composite));
                }
                if matches!(ty,Type::Path(p) if p.path.is_ident("char")) {
                    let mut chars = vec![];
                    for _ in 0..count {
                        let (Value::Character(c), _) = self.input_field(ty, level + 1, budget)?
                        else {
                            unreachable!()
                        };
                        chars.push(c as i128);
                    }
                    return Ok((Value::Array(chars), Shape::Chars));
                }
                let kind = match ty {
                    Type::Path(p) if path(&p.path) == "String" => RowKind::Text,
                    Type::Path(p)
                        if matches!(
                            path(&p.path).as_str(),
                            "Chars" | "marker::Chars" | "proconio::marker::Chars"
                        ) =>
                    {
                        RowKind::Chars
                    }
                    _ => RowKind::Numbers,
                };
                let mut data = vec![];
                let mut offsets = vec![0];
                for _ in 0..count {
                    match self.input_field(ty, level + 1, budget)?.0 {
                        Value::Int(n) => {
                            data.push(n);
                            continue;
                        }
                        Value::Array(row) if level == 0 => data.extend(row),
                        Value::Text(word) if level == 0 => {
                            data.extend(word.chars().map(|c| c as i128))
                        }
                        _ => return Err(err(s, "整数・文字列または二次元の配列が必要です")),
                    }
                    if data.len() > self.array_limit() {
                        return Err(err(
                            s,
                            format!("配列は合計 {} 要素以内です", self.array_limit()),
                        ));
                    }
                    offsets.push(data.len());
                }
                let grouped = level == 0
                    && (offsets.len() > 1
                        || kind != RowKind::Numbers
                        || matches!(ty, Type::Array(_) | Type::Slice(_)));
                if grouped {
                    if let Type::Tuple(tuple) = ty {
                        let cols = tuple.elems.len();
                        if cols == 0 || cols > 64 {
                            return Err(err(s, "タプルの要素数は1〜64です"));
                        }
                        return Ok((Value::Matrix { data, cols }, Shape::Tuples));
                    }
                    let cols = offsets.get(1).copied().unwrap_or(0);
                    if kind == RowKind::Text
                        || matches!(ty, Type::Slice(_))
                        || cols == 0
                        || offsets.windows(2).any(|w| w[1] - w[0] != cols)
                    {
                        return Ok((Value::Array(data), Shape::Segments(kind, offsets)));
                    }
                    Value::Matrix { data, cols }
                } else {
                    Value::Array(data)
                }
            }
            _ => return Err(err(s, "未対応の input! の指定です")),
        };
        let element = match t {
            Type::Array(a) => &*a.elem,
            Type::Slice(a) => &*a.elem,
            _ => t,
        };
        let shape = if matches!(element,Type::Path(p) if matches!(path(&p.path).as_str(),"Chars"|"marker::Chars"|"proconio::marker::Chars"))
        {
            Shape::Chars
        } else {
            Shape::Plain
        };
        Ok((value, shape))
    }
}
