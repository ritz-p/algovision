//! Collect structural relationships from parsed expressions. Names are joins, never keywords.
use syn::{
    visit::{self, Visit},
    BinOp, Expr, Local,
};

pub(super) fn simple(e: &Expr) -> &Expr {
    if let Expr::Paren(p) = e {
        simple(&p.expr)
    } else {
        e
    }
}
pub(super) fn name(e: &Expr) -> Option<String> {
    match simple(e) {
        Expr::Path(p) => Some(p.path.get_ident()?.to_string()),
        _ => None,
    }
}
pub(super) fn integer(e: &Expr, n: usize) -> bool {
    matches!(simple(e),Expr::Lit(l) if matches!(&l.lit,syn::Lit::Int(i) if i.base10_parse::<usize>().ok()==Some(n)))
}
pub(super) fn access(e: &Expr) -> Option<(String, String)> {
    let Expr::Index(i) = simple(e) else {
        return None;
    };
    Some((name(&i.expr)?, name(&i.index)?))
}
pub(super) fn plus(e: &Expr) -> Option<(&Expr, &Expr)> {
    let Expr::Binary(b) = simple(e) else {
        return None;
    };
    matches!(b.op, BinOp::Add(_)).then_some((simple(&b.left), simple(&b.right)))
}
pub(super) fn receiver(e: &Expr, method: &str) -> Option<String> {
    let Expr::MethodCall(m) = simple(e) else {
        return None;
    };
    if m.method == method {
        name(&m.receiver)
    } else {
        None
    }
}
// Coordinates a[row][col] and a[v / width][v % width] have different roles.
pub(super) enum Coordinates {
    Pair(String, String),
    Linear(String),
}
fn coordinates(row: &Expr, col: &Expr) -> Option<Coordinates> {
    if let (Some(r), Some(c)) = (name(row), name(col)) {
        return Some(Coordinates::Pair(r, c));
    }
    if let (Expr::Binary(a), Expr::Binary(b)) = (simple(row), simple(col)) {
        if matches!(a.op, BinOp::Div(_))
            && matches!(b.op, BinOp::Rem(_))
            && name(&a.left)? == name(&b.left)?
            && name(&a.right)? == name(&b.right)?
        {
            return Some(Coordinates::Linear(name(&a.left)?));
        }
    }
    None
}

#[derive(Default)]
pub(super) struct Facts<'a> {
    depth: usize,
    pub loops: std::collections::HashMap<(usize, usize), usize>,
    pub expressions: Vec<&'a Expr>,
    pub binaries: Vec<&'a syn::ExprBinary>,
    pub defs: Vec<(String, &'a Expr)>,
    pub stores: Vec<(String, String, &'a Expr)>,
    pub matrices: Vec<(String, Coordinates)>,
    pub calls: Vec<(String, &'a syn::ExprMethodCall)>,
    pub orderings: Vec<(String, String, String)>,
    pub equalities: Vec<(String, String, String)>,
    pub paired: Vec<(String, String, String, String)>,
    pub limits: Vec<(String, String)>,
    pub increments: Vec<String>,
    pub sums: Vec<(String, String)>,
    pub declarations: std::collections::HashMap<String, usize>,
}
impl<'a> Visit<'a> for Facts<'a> {
    // Nested function bodies have their own independent groups.
    fn visit_item_fn(&mut self, _: &'a syn::ItemFn) {}
    fn visit_expr(&mut self, e: &'a Expr) {
        use syn::spanned::Spanned;
        if matches!(e, Expr::Assign(_) | Expr::Binary(_) | Expr::MethodCall(_)) {
            self.expressions.push(e);
        }
        let is_loop = matches!(e, Expr::While(_) | Expr::ForLoop(_));
        if is_loop {
            self.depth += 1;
            let at = crate::location(e.span());
            self.loops.insert((at.line, at.column), self.depth);
        }
        visit::visit_expr(self, e);
        if is_loop {
            self.depth -= 1
        }
    }
    fn visit_expr_while(&mut self, w: &'a syn::ExprWhile) {
        if let (Some((pat, _)), Expr::Let(cond)) = (crate::containers::queue_loop(w), &*w.cond) {
            if let Ok((n, _)) = crate::binding(pat) {
                self.defs.push((n, &cond.expr));
            }
        }
        visit::visit_expr_while(self, w)
    }
    fn visit_local(&mut self, l: &'a Local) {
        if let (Ok((n, _)), Some(init)) = (crate::binding(&l.pat), &l.init) {
            *self.declarations.entry(n.clone()).or_default() += 1;
            self.defs.push((n, simple(&init.expr)));
        }
        visit::visit_local(self, l)
    }
    fn visit_expr_assign(&mut self, e: &'a syn::ExprAssign) {
        if let Some(n) = name(&e.left) {
            self.defs.push((n, simple(&e.right)))
        }
        if let Some((a, i)) = access(&e.left) {
            self.stores.push((a, i, simple(&e.right)))
        }
        visit::visit_expr_assign(self, e)
    }
    fn visit_expr_index(&mut self, e: &'a syn::ExprIndex) {
        if let Expr::Index(row) = simple(&e.expr) {
            if let (Some(n), Some(coords)) = (name(&row.expr), coordinates(&row.index, &e.index)) {
                self.matrices.push((n, coords))
            }
        }
        visit::visit_expr_index(self, e)
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if let Some(n) = name(&e.receiver) {
            self.calls.push((n, e))
        }
        visit::visit_expr_method_call(self, e)
    }
    fn visit_expr_binary(&mut self, e: &'a syn::ExprBinary) {
        self.binaries.push(e);
        if matches!(e.op, BinOp::Eq(_) | BinOp::Ne(_)) {
            if let (Some((a, i)), Some((b, j))) = (access(&e.left), access(&e.right)) {
                self.paired.push((a, i, b, j))
            }
        }
        if matches!(e.op, BinOp::Lt(_)) {
            if let (Some(i), Some(q)) = (name(&e.left), receiver(&e.right, "len")) {
                self.limits.push((i, q));
            }
        }
        if matches!(e.op, BinOp::AddAssign(_)) && integer(&e.right, 1) {
            if let Some(id) = name(&e.left) {
                self.increments.push(id);
            }
        }
        if matches!(
            e.op,
            BinOp::Eq(_) | BinOp::Lt(_) | BinOp::Gt(_) | BinOp::Le(_) | BinOp::Ge(_)
        ) {
            for (a, b) in [(&e.left, &e.right), (&e.right, &e.left)] {
                if let (Some((n, i)), Some(t)) = (access(a), name(b)) {
                    if matches!(e.op, BinOp::Eq(_)) {
                        self.equalities.push((n, i, t))
                    } else {
                        self.orderings.push((n, i, t))
                    }
                }
            }
        }
        if matches!(e.op, BinOp::Add(_)) {
            if let (Some((a, i)), Some((b, j))) = (access(&e.left), access(&e.right)) {
                if i == j {
                    self.sums.push((a, b))
                }
            }
        }
        visit::visit_expr_binary(self, e)
    }
}

impl Facts<'_> {
    pub fn push_of(&self, index: &str) -> Option<String> {
        self.calls.iter().find_map(|(n, m)| {
            (m.method == "push" && name(m.args.first()?)?.as_str() == index).then(|| n.clone())
        })
    }
    pub fn queue_head(&self, base: &str) -> Option<String> {
        self.defs.iter().find_map(|(_, rhs)| {
            let (array, idx) = access(rhs)?;
            if array != base {
                return None;
            }
            let advances = self.increments.contains(&idx)
                || self.defs.iter().any(|(n, e)| {
                    n == &idx
                        && plus(e)
                            .is_some_and(|(l, r)| name(l).as_ref() == Some(&idx) && integer(r, 1))
                });
            let from_zero = self.defs.iter().any(|(n, e)| n == &idx && integer(e, 0));
            let bounded = self.limits.iter().any(|(k, q)| k == &idx && q == base);
            (advances && from_zero && bounded).then_some(idx)
        })
    }
    pub fn source_of(&self, current: &str) -> Option<String> {
        self.defs.iter().find_map(|(n, rhs)| {
            if n != current {
                return None;
            }
            if let Expr::MethodCall(call) = rhs {
                if call.method == "unwrap" {
                    if let Some(q) = receiver(&call.receiver, "pop_front") {
                        return Some(q);
                    }
                }
            }
            if let Some(queue) = receiver(rhs, "remove").or_else(|| receiver(rhs, "pop_front")) {
                return Some(queue);
            }
            if let Expr::Index(i) = rhs {
                let base = name(&i.expr)?;
                if self.queue_head(&base).is_some()
                    || self
                        .calls
                        .iter()
                        .any(|(a, m)| *a == base && m.method == "pop")
                {
                    return Some(base);
                }
            }
            None
        })
    }
}
