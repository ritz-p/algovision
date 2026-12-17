use super::{facts::*, hint};
use algovision_trace::ViewHint;
use syn::Expr;

impl Facts<'_> {
    // Find a relaxation such as d[v] = d[u] + cost, including a local temporary.
    fn relaxation(&self, neighbor: &str) -> Option<(String, String)> {
        for (array, i, rhs) in &self.stores {
            if i != neighbor {
                continue;
            }
            let temp = name(rhs);
            for expr in std::iter::once(*rhs).chain(
                self.defs
                    .iter()
                    .filter(|(n, _)| Some(n) == temp.as_ref())
                    .map(|(_, e)| *e),
            ) {
                if let Some((a, b)) = plus(expr) {
                    for e in [a, b] {
                        if let Some((base, current)) = access(e) {
                            if base == *array && current != neighbor {
                                return Some((base, current));
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn reconstruction(&self, prev: &str) -> Option<(String, String)> {
        // A path buffer receives a cursor which follows predecessor links, starting at the goal.
        for (node, rhs) in &self.defs {
            if let Some((base, i)) = access(rhs) {
                if base != prev || i != *node {
                    continue;
                }
                let path = self.push_of(node)?;
                let goal = self
                    .defs
                    .iter()
                    .find_map(|(n, e)| if n == node { name(e) } else { None })?;
                return Some((path, goal));
            }
        }
        None
    }

    // A rectangular list of neighbors may use -1 to fill unused slots.
    pub fn neighbors(&self, matrix: &str, data: &[i128], cols: usize) -> Option<ViewHint> {
        let rows = data.len() / cols;
        if rows > 64 || data.iter().any(|&id| id < -1 || id >= rows as i128) {
            return None;
        }
        for (v, e) in &self.defs {
            let Expr::Index(i) = e else { continue };
            let Some((array, u)) = access(&i.expr) else {
                continue;
            };
            if matrix != array || v == &u {
                continue;
            }
            let Some(q) = self.source_of(&u) else {
                continue;
            };
            if !self.calls.iter().any(|(a, m)| {
                a == &q
                    && (m.method == "push" || m.method == "push_back")
                    && m.args.first().and_then(name).as_ref() == Some(v)
            }) {
                continue;
            }
            let Some((seen, _, _)) = self
                .stores
                .iter()
                .find(|(_, idx, rhs)| (idx == v || idx == &u) && integer(rhs, 1))
            else {
                continue;
            };
            let mut h = hint("graph", "隣接リストから次の頂点を取り出し、訪問状態を更新");
            h.fields.insert("neighbors", "true".into());
            if let Some(method) = self.frontier_method(&q) {
                h.fields.insert("method", method.into());
            }
            h.fields.insert("current", u.clone());
            h.fields.insert("seen", seen.clone());
            if let Some(head) = self.queue_head(&q) {
                h.fields.insert("head", head);
            }
            h.fields.insert("frontier", q);
            if let Some(order) = self.push_of(&u) {
                h.fields.insert("order", order);
            }
            if let Some((p, _, _)) = self
                .stores
                .iter()
                .find(|(_, idx, rhs)| idx == v && name(rhs).as_ref() == Some(&u))
            {
                if let Some((path, goal)) = self.reconstruction(p) {
                    h.fields.insert("path", path);
                    h.fields.insert("goal", goal);
                }
            }
            return Some(h);
        }
        None
    }

    fn frontier_method(&self, q: &str) -> Option<&'static str> {
        let pop = self
            .calls
            .iter()
            .any(|(n, m)| n == q && (m.method == "pop" || m.method == "pop_back"));
        let shift = self.queue_head(q).is_some()
            || self.calls.iter().any(|(n, m)| {
                n == q
                    && (m.method == "pop_front"
                        || m.method == "remove" && m.args.first().is_some_and(|e| integer(e, 0)))
            });
        (pop != shift).then_some(if pop { "dfs" } else { "bfs" })
    }
    pub fn traversal(&self, matrix: &str, square: bool) -> Option<ViewHint> {
        for (n, coords) in &self.matrices {
            if n != matrix {
                continue;
            }
            let (mode, u, v) = match coords {
                Coordinates::Pair(u, v) if square && u != v => ("graph", u.clone(), v),
                Coordinates::Linear(v) => {
                    let Some((_, u)) = self.relaxation(v) else {
                        continue;
                    };
                    ("maze", u, v)
                }
                _ => continue,
            };
            let distance = self
                .relaxation(v)
                .filter(|(_, index)| *index == u)
                .map(|(d, _)| d);
            let seen = self
                .stores
                .iter()
                .find(|(_, idx, rhs)| (idx == v || *idx == u) && integer(rhs, 1));
            let prev = self
                .stores
                .iter()
                .find(|(_, idx, rhs)| idx == v && name(rhs).as_ref() == Some(&u));
            let frontier = self.source_of(&u).filter(|f| {
                self.calls.iter().any(|(a, m)| {
                    a == f
                        && (m.method == "push" || m.method == "push_back")
                        && m.args.first().and_then(name).as_ref() == Some(v)
                })
            });
            if mode == "graph" && distance.is_none() {
                if let Some(f) = &frontier {
                    if let Some(h) = self.topology(&u, v, f) {
                        return Some(h);
                    }
                } else if let Some(h) = self.spanning(matrix, &u, v) {
                    return Some(h);
                }
            }
            // A square matrix alone is not evidence of a graph.
            if !(distance.is_some() && prev.is_some()
                || frontier.is_some() && (seen.is_some() || distance.is_some()))
            {
                continue;
            }
            let mut h = hint(
                mode,
                if mode == "maze" {
                    "一次元の位置を行・列に変換し、隣接マスの距離を更新"
                } else {
                    "隣接行列を参照し、探索候補や距離を更新"
                },
            );
            let fields = &mut h.fields;
            if mode == "graph" && frontier.is_none() && distance.is_some() {
                if let Some((s, _, _)) = seen {
                    fields.insert("reached", s.clone());
                }
            }
            fields.insert("current", u);
            if let Some(f) = frontier {
                if let Some(head) = self.queue_head(&f) {
                    fields.insert("head", head);
                }
                if mode == "graph" && distance.is_none() {
                    if let Some(order) = self.push_of(&fields["current"]) {
                        fields.insert("order", order);
                    }
                    if let Some(method) = self.frontier_method(&f) {
                        h.reason = if method == "dfs" {
                            "末尾から候補を取り出し、隣接頂点を追加"
                        } else {
                            "先頭から候補を取り出し、隣接頂点を末尾に追加"
                        };
                        fields.insert("method", method.into());
                    }
                }
                fields.insert("frontier", f);
            }
            if let Some((s, _, _)) = seen {
                fields.insert("seen", s.clone());
            }
            if let Some((p, _, _)) = prev {
                fields.insert("previous", p.clone());
                if let Some((path, goal)) = self.reconstruction(p) {
                    fields.insert("path", path);
                    fields.insert("goal", goal);
                }
            }
            if let Some(d) = distance {
                if let Some(other) = self.sums.iter().find_map(|(a, b)| {
                    if a == &d {
                        Some(b)
                    } else if b == &d {
                        Some(a)
                    } else {
                        None
                    }
                }) {
                    fields.insert("estimate", other.clone());
                }
                if mode == "graph" && fields.contains_key("frontier") && fields.contains_key("seen")
                {
                    if fields.contains_key("estimate") {
                        fields.insert("method", "astar".into());
                        h.reason = "距離に推定値を加えて候補を比較し、経路を緩和";
                    } else if self.binaries.iter().any(|b| {
                        matches!(b.op, syn::BinOp::Lt(_) | syn::BinOp::Gt(_))
                            && access(&b.left).is_some_and(|(a, _)| a == d)
                            && access(&b.right).is_some_and(|(a, _)| a == d)
                    }) {
                        fields.insert("method", "dijkstra".into());
                        h.reason = "候補の距離を比較し、訪問を確定して辺の重みで緩和";
                    }
                }
                fields.insert("distance", d);
            }
            return Some(h);
        }
        None
    }
}
pub(super) fn child(e: &Expr, index: &str, offset: usize) -> bool {
    let Some((Expr::Binary(product), c)) = plus(e) else {
        return false;
    };
    let double = matches!(product.op, syn::BinOp::Mul(_))
        && [
            (product.left.as_ref(), product.right.as_ref()),
            (product.right.as_ref(), product.left.as_ref()),
        ]
        .iter()
        .any(|(a, b)| integer(a, 2) && name(b).as_deref() == Some(index));
    double && integer(c, offset)
}
