use super::*;
use syn::BinOp as B;

pub(super) fn constant(p: &syn::Path) -> Option<i128> {
    let offset = usize::from(p.segments.len() == 3 && p.segments[0].ident == "std");
    if p.segments.len() != 2 + offset {
        return None;
    }
    let (lo, hi) = match p.segments[offset].ident.to_string().as_str() {
        "usize" | "u64" => (0, MAX_INT),
        "isize" | "i64" => (MIN_INT, i64::MAX as i128),
        "u32" => (0, u32::MAX as i128),
        "i32" => (i32::MIN as i128, i32::MAX as i128),
        "u16" => (0, u16::MAX as i128),
        "i16" => (i16::MIN as i128, i16::MAX as i128),
        "u8" => (0, u8::MAX as i128),
        "i8" => (i8::MIN as i128, i8::MAX as i128),
        _ => return None,
    };
    match p.segments[offset + 1].ident.to_string().as_str() {
        "MIN" => Some(lo),
        "MAX" => Some(hi),
        _ => None,
    }
}
pub(super) fn float(n: f64, s: Span) -> Result<Value> {
    if n.is_finite() {
        Ok(Value::Float(n))
    } else {
        Err(err(s, "有限の浮動小数点数が必要です"))
    }
}
pub(super) fn float_math(op: &B, a: f64, b: f64, s: Span) -> Result<Value> {
    float(
        match op {
            B::Add(_) | B::AddAssign(_) => a + b,
            B::Sub(_) | B::SubAssign(_) => a - b,
            B::Mul(_) | B::MulAssign(_) => a * b,
            B::Div(_) | B::DivAssign(_) => a / b,
            B::Rem(_) | B::RemAssign(_) => a % b,
            _ => return Err(err(s, "未対応の小数の演算です")),
        },
        s,
    )
}
pub(super) fn cast_float(f: f64, ty: &syn::Type, s: Span) -> Result<Value> {
    let syn::Type::Path(p) = ty else {
        return Err(err(s, "整数型が必要です"));
    };
    Ok(Value::Int(match input::path(&p.path).as_str() {
        "i128" if (MIN_INT..=MAX_INT).contains(&(f as i128)) => f as i128,
        "u128" if (f as u128) <= MAX_INT as u128 => (f as u128) as i128,
        "i128" | "u128" => return Err(err(s, "整数の範囲超過です")),
        "i8" => i128::from(f as i8),
        "i16" => i128::from(f as i16),
        "i32" => i128::from(f as i32),
        "u8" => i128::from(f as u8),
        "u16" => i128::from(f as u16),
        "u32" => i128::from(f as u32),
        "usize" | "u64" => i128::from(f as u64),
        "isize" | "i64" => i128::from(f as i64),
        _ => return Err(err(s, "変換先が不正です")),
    }))
}
impl Machine<'_> {
    pub(super) fn float_method(&mut self, m: &syn::ExprMethodCall) -> Result<Value> {
        let s = m.span();
        let invalid = || err(s, "f64 とメソッドの引数を確認してください");
        let Value::Float(x) = self.eval(&m.receiver)? else {
            return Err(invalid());
        };
        let n = match (m.method.to_string().as_str(), m.args.len()) {
            ("sqrt", 0) => x.sqrt(),
            ("round", 0) => x.round(),
            ("floor", 0) => x.floor(),
            ("ceil", 0) => x.ceil(),
            ("sin", 0) => x.sin(),
            ("cos", 0) => x.cos(),
            ("tan", 0) => x.tan(),
            ("powi", 1) => x.powi(i32::try_from(self.integer(&m.args[0])?).map_err(|_| invalid())?),
            ("powf" | "hypot", 1) => {
                let Value::Float(y) = self.eval(&m.args[0])? else {
                    return Err(invalid());
                };
                if m.method == "powf" {
                    x.powf(y)
                } else {
                    x.hypot(y)
                }
            }
            _ => return Err(invalid()),
        };
        float(n, s)
    }
}
