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
}
impl Cursor {
    pub fn new(s: &str, ascii: bool) -> Self {
        Self {
            data: s.into(),
            offset: 0,
            ascii,
        }
    }
    pub fn read(&mut self, line: bool) -> String {
        let rest = &self.data[self.offset..];
        let end = if line {
            rest.find('\n').map(|i| i + 1).unwrap_or(rest.len())
        } else {
            rest.len()
        };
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
        (end > 0).then_some(&rest[..end])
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
            UseTree::Name(n) => matches!(
                format!("{base}{}", n.ident).as_str(),
                "std::io"
                    | "std::io::self"
                    | "std::io::stdin"
                    | "std::io::Read"
                    | "std::io::BufRead"
                    | "proconio::input"
                    | "proconio::marker::Chars"
                    | "proconio::marker::Bytes"
                    | "proconio::marker::Usize1"
                    | "proconio::marker::Isize1"
            ),
            UseTree::Glob(_) => matches!(base, "std::io::" | "proconio::marker::"),
            _ => false,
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
    let ty = ty.strip_prefix("proconio::marker::").unwrap_or(ty);
    match ty {
        "String" => return Ok(Value::Text(word.to_string())),
        "char" => return word.parse().map(Value::Character).map_err(|_| failure()),
        "bool" => return word.parse().map(Value::Bool).map_err(|_| failure()),
        "Chars" | "Bytes" => {
            let values: Vec<i64> = if ty == "Chars" {
                word.chars().map(|c| c as i64).collect()
            } else {
                word.bytes().map(i64::from).collect()
            };
            if values.len() > MAX_ARRAY {
                return Err(err(s, "標準入力の文字列が 1024 要素を超えました"));
            }
            return Ok(Value::Array(values));
        }
        _ => (),
    }
    let n = word.parse::<i64>().map_err(|_| failure())?;
    let ok = match ty {
        "usize" | "u64" | "u128" | "Usize1" => !word.starts_with('-'),
        "u8" => word.parse::<u8>().is_ok(),
        "u16" => word.parse::<u16>().is_ok(),
        "u32" => word.parse::<u32>().is_ok(),
        "i8" => i8::try_from(n).is_ok(),
        "i16" => i16::try_from(n).is_ok(),
        "i32" => i32::try_from(n).is_ok(),
        "isize" | "i64" | "i128" | "Isize1" => true,
        _ => return Err(err(s, format!("未対応の入力型です　{ty}"))),
    };
    if !ok || n.unsigned_abs() > MAX_INT as u64 {
        return Err(failure());
    }
    if ty == "Usize1" && n == 0 {
        return Err(err(s, "標準入力の Usize1 には 1 以上を指定してください"));
    }
    let value = n - i64::from(matches!(ty, "Usize1" | "Isize1"));
    if value < -MAX_INT {
        return Err(failure());
    }
    Ok(Value::Int(value))
}
struct Field {
    mutable: bool,
    name: syn::Ident,
    ty: Type,
}
impl Parse for Field {
    fn parse(p: ParseStream) -> syn::Result<Self> {
        let mutable = p.parse::<Option<Token![mut]>>()?.is_some();
        let name = p.parse()?;
        p.parse::<Token![:]>()?;
        Ok(Self {
            mutable,
            name,
            ty: p.parse()?,
        })
    }
}
impl Machine<'_> {
    pub fn input_macro(&mut self, m: &syn::Macro) -> Result<()> {
        let fields = m
            .parse_body_with(Punctuated::<Field, Token![,]>::parse_terminated)
            .map_err(syntax)?;
        for f in fields {
            self.pending = Inputs::default();
            let s = f.name.span();
            let ty = &f.ty;
            let mut budget = MAX_ARRAY;
            let (value, shape) = self.input_field(ty, 0, &mut budget).map_err(|mut error| {
                error.message = format!("{}　{}", f.name, error.message);
                error
            })?;
            self.declare(
                f.name.to_string(),
                Variable {
                    value,
                    shape,
                    mutable: f.mutable,
                    fixed: false,
                },
                s,
            )?;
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
        let value =
            match t {
                Type::Path(p) => {
                    *budget = budget
                        .checked_sub(1)
                        .ok_or_else(|| err(s, "標準入力は配列ごとに 1024 要素までです"))?;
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
                        let (Value::Int(n), _) = self.input_field(ty, level + 1, budget)? else {
                            return Err(err(s, "整数タプルが必要です"));
                        };
                        values.push(n)
                    }
                    return Ok((Value::Array(values), Shape::Tuple(tuple.elems.len())));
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
                    if count > MAX_ARRAY {
                        return Err(err(s, "配列の長さは 1024 以内にしてください"));
                    }
                    let mut data = vec![];
                    let mut cols = None;
                    for _ in 0..count {
                        match self.input_field(ty, level + 1, budget)?.0 {
                            Value::Int(n) if cols.is_none() => data.push(n),
                            Value::Array(row)
                                if level == 0
                                    && !row.is_empty()
                                    && data.len() + row.len() <= MAX_ARRAY
                                    && *cols.get_or_insert(row.len()) == row.len() =>
                            {
                                data.extend(row)
                            }
                            _ => return Err(err(
                                s,
                                "整数配列または長さが等しい行列（合計 1024 要素以内）が必要です",
                            )),
                        }
                    }
                    if let Some(cols) = cols {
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
        let shape = if matches!(element,Type::Path(p) if matches!(path(&p.path).as_str(),"Chars"|"proconio::marker::Chars"))
        {
            Shape::Chars
        } else {
            Shape::Plain
        };
        Ok((value, shape))
    }
}
