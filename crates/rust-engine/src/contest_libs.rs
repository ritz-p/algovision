use super::*;
use syn::{BinOp as B, UseTree};
const MOD: i128 = 998_244_353;

#[derive(Default)]
pub(super) struct Imports {
    union: bool,
    mint: Vec<String>,
}
impl Imports {
    pub fn read(file: &syn::File) -> Self {
        fn collect(tree: &UseTree, prefix: &str, imports: &mut Imports) {
            match tree {
                UseTree::Path(p) => collect(&p.tree, &format!("{prefix}{}::", p.ident), imports),
                UseTree::Group(g) => {
                    for t in &g.items {
                        collect(t, prefix, imports)
                    }
                }
                UseTree::Name(n) if prefix == "petgraph::unionfind::" && n.ident == "UnionFind" => {
                    imports.union = true
                }
                UseTree::Name(n)
                    if matches!(prefix, "ac_library::" | "ac_library::modint::")
                        && n.ident == "ModInt998244353" =>
                {
                    imports.mint.push(n.ident.to_string())
                }
                UseTree::Rename(r)
                    if matches!(prefix, "ac_library::" | "ac_library::modint::")
                        && r.ident == "ModInt998244353" =>
                {
                    imports.mint.push(r.rename.to_string())
                }
                _ => (),
            }
        }
        let mut imports = Self::default();
        for item in &file.items {
            if let syn::Item::Use(u) = item {
                collect(&u.tree, "", &mut imports)
            }
        }
        imports
    }
    fn mint_new(&self, expr: &Expr) -> bool {
        matches!(expr,Expr::Path(p) if input::path(&p.path).strip_suffix("::new").is_some_and(|t|self.mint.iter().any(|name|name==t)))
    }
}
fn power(mut a: i128, mut b: i128) -> i128 {
    let mut result = 1;
    while b > 0 {
        if b & 1 != 0 {
            result = result * a % MOD
        }
        a = a * a % MOD;
        b >>= 1;
    }
    result
}
pub(super) fn calculate(op: &B, a: i128, b: i128, s: Span) -> Result<i128> {
    let a = a.rem_euclid(MOD);
    let b = b.rem_euclid(MOD);
    let v = match op {
        B::Add(_) | B::AddAssign(_) => a + b,
        B::Sub(_) | B::SubAssign(_) => a - b,
        B::Mul(_) | B::MulAssign(_) => a * b,
        B::Div(_) | B::DivAssign(_) if b != 0 => a * power(b, MOD - 2),
        B::Div(_) | B::DivAssign(_) => return Err(err(s, "ModInt を 0 で割ることはできません")),
        _ => return Err(err(s, "ModInt の演算は + - * / に対応しています")),
    };
    Ok(v.rem_euclid(MOD))
}
impl Machine<'_> {
    fn mint_expr(&self, e: &Expr) -> bool {
        match e {
            Expr::Paren(p) => self.mint_expr(&p.expr),
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => self.mint_expr(&u.expr),
            Expr::Call(c) => self.imports.mint_new(&c.func),
            Expr::Path(_) => ident(e).is_ok_and(|n| {
                self.variable(&n, e.span())
                    .is_ok_and(|var| var.shape == Shape::Mint)
            }),
            Expr::MethodCall(m) if m.method == "pow" || m.method == "inv" => {
                self.mint_expr(&m.receiver)
            }
            Expr::Binary(b) if matches!(b.op, B::Add(_) | B::Sub(_) | B::Mul(_) | B::Div(_)) => {
                self.mint_expr(&b.left) || self.mint_expr(&b.right)
            }
            _ => false,
        }
    }
    pub(super) fn contest_value(&mut self, e: &Expr) -> Result<Option<(Value, Shape)>> {
        let s = e.span();
        match e {
            Expr::Unary(u)
                if !self.imports.mint.is_empty()
                    && matches!(u.op, syn::UnOp::Neg(_))
                    && self.mint_expr(&u.expr) =>
            {
                Ok(Some((
                    Value::Int((-self.integer(&u.expr)?).rem_euclid(MOD)),
                    Shape::Mint,
                )))
            }
            Expr::Call(c) if c.args.len() == 1 && self.imports.mint_new(&c.func) => Ok(Some((
                Value::Int(self.integer(&c.args[0])?.rem_euclid(MOD)),
                Shape::Mint,
            ))),
            Expr::Call(c)
                if self.imports.union
                    && c.args.len() == 1
                    && matches!(&*c.func,Expr::Path(p) if input::path(&p.path)=="UnionFind::new") =>
            {
                let n = self.index(&c.args[0])?;
                if n > self.array_limit() / 2 {
                    return Err(err(s, "UnionFind の要素数が配列上限を超えました"));
                }
                let data = (0..n).flat_map(|i| [i as i128, 0]).collect();
                Ok(Some((Value::Matrix { data, cols: 2 }, Shape::UnionFind)))
            }
            Expr::MethodCall(m)
                if !self.imports.mint.is_empty()
                    && matches!(m.method.to_string().as_str(), "val" | "pow" | "inv")
                    && self.mint_expr(&m.receiver) =>
            {
                let a = self.integer(&m.receiver)?;
                let x = match (m.method.to_string().as_str(), m.args.len()) {
                    ("val", 0) => return Ok(Some((Value::Int(a), Shape::Plain))),
                    ("pow", 1) => {
                        let exp = self.integer(&m.args[0])?;
                        if exp < 0 {
                            return Err(err(s, "指数は非負整数です"));
                        }
                        power(a, exp)
                    }
                    ("inv", 0) if a != 0 => power(a, MOD - 2),
                    _ => return Err(err(s, "ModInt の引数と逆元の有無を確認してください")),
                };
                Ok(Some((Value::Int(x), Shape::Mint)))
            }
            Expr::MethodCall(m) if self.imports.union => self.union_method(m),
            _ => Ok(None),
        }
    }
    fn root_node(&mut self, name: &str, mut node: usize, s: Span) -> Result<usize> {
        let Value::Matrix { data, .. } = &self.variable(name, s)?.value else {
            return Err(err(s, "UnionFind が必要です"));
        };
        let n = data.len() / 2;
        for _ in 0..n {
            if node >= n {
                break;
            }
            let parent = self.iter_read(name, node * 2, s)? as usize;
            if parent == node {
                return Ok(node);
            }
            node = parent
        }
        Err(err(s, "UnionFind の添字が範囲外です"))
    }
    pub(super) fn union_method(
        &mut self,
        m: &syn::ExprMethodCall,
    ) -> Result<Option<(Value, Shape)>> {
        let s = m.span();
        if !matches!(m.method.to_string().as_str(), "union" | "equiv" | "find") {
            return Ok(None);
        }
        let Ok(name) = ident(&m.receiver) else {
            return Ok(None);
        };
        if !self
            .variable(&name, s)
            .is_ok_and(|v| v.shape == Shape::UnionFind)
        {
            return Ok(None);
        }
        if m.args.len() != if m.method == "find" { 1 } else { 2 } {
            return Err(err(s, "UnionFind の引数の個数を確認してください"));
        }
        let a = self.index(&m.args[0])?;
        let b = m.args.get(1).map(|x| self.index(x)).transpose()?;
        let mut left = self.root_node(&name, a, s)?;
        let Some(b) = b else {
            return Ok(Some((Value::Int(left as i128), Shape::Plain)));
        };
        let mut right = self.root_node(&name, b, s)?;
        if m.method == "equiv" {
            return Ok(Some((Value::Bool(left == right), Shape::Plain)));
        }
        self.writable(&name, s)?;
        if left != right {
            let l = self.iter_read(&name, left * 2 + 1, s)?;
            let r = self.iter_read(&name, right * 2 + 1, s)?;
            if l < r {
                std::mem::swap(&mut left, &mut right)
            }
            for (index, value) in [(2 * right, left as i128), (2 * left + 1, l + 1)]
                .into_iter()
                .take(1 + usize::from(l == r))
            {
                let Value::Matrix { data, .. } = &mut self.writable(&name, s)?.value else {
                    return Err(err(s, "UnionFind が必要です"));
                };
                data[index] = value;
                self.emit(
                    s,
                    Action::ArrayWrite {
                        name: name.clone(),
                        index,
                        value: Some(value),
                    },
                )?;
            }
        }
        Ok(Some((Value::Bool(left != right), Shape::Plain)))
    }
}
