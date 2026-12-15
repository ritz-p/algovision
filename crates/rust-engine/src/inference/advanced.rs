//! Join complementary operations on the same bindings, e.g. a forward
//! capacity decrement and its reverse increment by the very same amount.
use super::*;
use std::collections::BTreeMap;
type Fields = BTreeMap<&'static str, String>;
type Detection = (String, &'static str, &'static str, Fields);

fn cell(e: &Expr) -> Option<(String, String, String)> {
    let Expr::Index(i) = simple(e) else {
        return None;
    };
    let (a, u) = access(&i.expr)?;
    Some((a, u, name(&i.index)?))
}
fn indexed(e: &Expr) -> Option<(String, &Expr)> {
    let Expr::Index(i) = simple(e) else {
        return None;
    };
    Some((name(&i.expr)?, simple(&i.index)))
}
fn hash_step(e: &Expr) -> Option<(String, String, String)> {
    let Expr::Binary(b) = simple(e) else {
        return None;
    };
    if !matches!(b.op, BinOp::Rem(_)) {
        return None;
    }
    let (Expr::Binary(m), addend) = plus(&b.left)? else {
        return None;
    };
    if !matches!(m.op, BinOp::Mul(_)) {
        return None;
    }
    Some((indexed(addend)?.0, name(&m.right)?, name(&b.right)?))
}
impl Facts<'_> {
    pub(super) fn advanced(&self) -> Option<Detection> {
        self.flow_graph()
            .or_else(|| self.components())
            .or_else(|| self.interval_tree())
            .or_else(|| self.prefix_match())
            .or_else(|| self.rolling())
    }
    fn stack_name(&self) -> Option<String> {
        self.calls.iter().find_map(|(a, c)| {
            (c.method == "pop" && self.calls.iter().any(|(b, m)| a == b && m.method == "push"))
                .then(|| a.clone())
        })
    }
    fn flow_graph(&self) -> Option<Detection> {
        let path = self.stack_name()?;
        for b in &self.binaries {
            if !matches!(b.op, BinOp::SubAssign(_)) {
                continue;
            }
            let Some((r, u, v)) = cell(&b.left) else {
                continue;
            };
            let Some(delta) = name(&b.right) else {
                continue;
            };
            if !self.binaries.iter().any(|c| {
                matches!(c.op, BinOp::AddAssign(_))
                    && cell(&c.left).is_some_and(|(a, i, j)| a == r && i == v && j == u)
                    && name(&c.right).as_ref() == Some(&delta)
            }) {
                continue;
            }
            let total = self.binaries.iter().find_map(|c| {
                if matches!(c.op, BinOp::AddAssign(_)) && name(&c.right).as_ref() == Some(&delta) {
                    name(&c.left)
                } else {
                    None
                }
            })?;
            let capacity = self
                .defs
                .iter()
                .find_map(|(a, e)| if *a == r { name(e) } else { None })?;
            let level = self.stores.iter().find_map(|(a, i, e)| {
                let (l, h) = plus(e)?;
                let (src, j) = access(l)?;
                (*i == v && src == *a && j == u && integer(h, 1)).then(|| a.clone())
            });
            let mut f = Fields::from([
                ("path", path),
                ("residual", r),
                ("current", u),
                ("other", v),
                ("delta", delta),
                ("total", total),
            ]);
            let algo = if let Some(l) = level {
                f.insert("level", l);
                "dinic"
            } else {
                "ford"
            };
            f.insert("algorithm", algo.into());
            return Some((
                capacity,
                "graph",
                "経路に沿って正方向の容量を減らし逆方向に同量を加算",
                f,
            ));
        }
        None
    }
    fn components(&self) -> Option<Detection> {
        let stack = self.stack_name()?;
        let order = self.calls.iter().find_map(|(a, m)| {
            (a != &stack
                && m.method == "remove"
                && self.calls.iter().any(|(b, c)| a == b && c.method == "push"))
            .then(|| a.clone())
        })?;
        self.matrices.iter().find_map(|(a, coords)| {
            let Coordinates::Pair(u, v) = coords else {
                return None;
            };
            if u == v
                || !self
                    .matrices
                    .iter()
                    .any(|(b, c)| a == b && matches!(c,Coordinates::Pair(i,j) if i==v&&j==u))
            {
                return None;
            }
            let (component, total) = self.stores.iter().find_map(|(c, i, e)| {
                let n = name(e)?;
                (i == v && self.increments.contains(&n)).then(|| (c.clone(), n))
            })?;
            let (seen, _, _) = self
                .stores
                .iter()
                .find(|(_, i, e)| i == v && integer(e, 1))?;
            Some((
                a.clone(),
                "graph",
                "辺を両方向から探索し、帰りがけ順を使って成分を割り当て",
                Fields::from([
                    ("algorithm", "scc".into()),
                    ("frontier", stack.clone()),
                    ("order", order.clone()),
                    ("component", component),
                    ("total", total),
                    ("seen", seen.clone()),
                    ("current", u.clone()),
                ]),
            ))
        })
    }
    fn interval_tree(&self) -> Option<Detection> {
        let adds = || {
            self.binaries
                .iter()
                .filter(|b| matches!(b.op, BinOp::AddAssign(_)))
        };
        for b in adds() {
            let (Some(total), Some((tree, p))) = (name(&b.left), access(&b.right)) else {
                continue;
            };
            for update in adds() {
                let Some((aux, i)) = access(&update.right) else {
                    continue;
                };
                if i != p || aux == tree {
                    continue;
                }
                if name(&update.left).as_ref() == Some(&p)
                    && self.binaries.iter().any(|c| {
                        matches!(c.op, BinOp::SubAssign(_))
                            && name(&c.left).as_ref() == Some(&p)
                            && access(&c.right).is_some_and(|(a, j)| a == aux && j == p)
                    })
                {
                    return Some((
                        tree,
                        "heap",
                        "同じ幅を足して更新し、引きながら累積和を計算",
                        Fields::from([
                            ("algorithm", "fenwick".into()),
                            ("width", aux),
                            ("total", total),
                            ("current", p),
                        ]),
                    ));
                }
                if let Some((dest, child)) = access(&update.left) {
                    if dest != aux || child == p {
                        continue;
                    }
                    for add in adds() {
                        if !access(&add.left).is_some_and(|(a, j)| a == tree && j == child) {
                            continue;
                        }
                        let Expr::Binary(m) = simple(&add.right) else {
                            continue;
                        };
                        let Expr::Binary(d) = simple(&m.right) else {
                            continue;
                        };
                        if !matches!(m.op, BinOp::Mul(_))
                            || !matches!(d.op, BinOp::Sub(_))
                            || !access(&m.left).is_some_and(|(a, j)| a == aux && j == p)
                        {
                            continue;
                        }
                        let (hi, _) = access(&d.left)?;
                        let (lo, _) = access(&d.right)?;
                        return Some((
                            tree,
                            "heap",
                            "親の保留値を子へ伝播し、区間長を掛けて和を更新",
                            Fields::from([
                                ("algorithm", "lazy".into()),
                                ("lazy", aux),
                                ("current", p),
                                ("total", total),
                                ("lower", lo),
                                ("upper", hi),
                            ]),
                        ));
                    }
                }
            }
        }
        None
    }
    fn prefix_match(&self) -> Option<Detection> {
        self.binaries.iter().find_map(|b| {
            if !matches!(b.op, BinOp::Eq(_)) {
                return None;
            }
            let (text, offset) = indexed(&b.left)?;
            let (z, i) = access(offset)?;
            let (other, at) = indexed(&b.right)?;
            let (base, extra) = plus(at)?;
            if text != other || name(base)? != i || access(extra)? != (z.clone(), i.clone()) {
                return None;
            }
            let left = self
                .defs
                .iter()
                .find(|(_, e)| name(e).as_ref() == Some(&i))?;
            let right = self.defs.iter().find(|(_, e)| {
                plus(e).is_some_and(|(l, r)| {
                    name(l).as_ref() == Some(&i) && access(r).is_some_and(|(a, j)| a == z && j == i)
                })
            })?;
            Some((
                text,
                "cells",
                "先頭と各位置を照合して共通接頭辞の長さと右端を更新",
                Fields::from([
                    ("algorithm", "z".into()),
                    ("z", z),
                    ("current", i),
                    ("range", format!("{},{}", left.0, right.0)),
                ]),
            ))
        })
    }
    fn rolling(&self) -> Option<Detection> {
        let steps = self
            .defs
            .iter()
            .filter_map(|(n, e)| Some((n, hash_step(e)?)))
            .collect::<Vec<_>>();
        let (hash, (text, base, modulus)) = steps
            .iter()
            .find(|s| steps.iter().filter(|t| t == s).count() > 1)?;
        let (target, (pattern, _, _)) = steps
            .iter()
            .find(|(n, (a, b, m))| n != hash && a != text && b == base && m == modulus)?;
        let (hits, push) = self.calls.iter().find(|(_, m)| m.method == "push")?;
        Some((
            text.clone(),
            "cells",
            "同じ基数と法でパターンと移動窓のハッシュを計算",
            Fields::from([
                ("algorithm", "rolling".into()),
                ("hash", (*hash).clone()),
                ("targetHash", (*target).clone()),
                ("pattern", pattern.clone()),
                ("current", name(push.args.first()?)?),
                ("foundList", hits.clone()),
            ]),
        ))
    }
}
