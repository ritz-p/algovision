use super::{facts::*, hint, traversal, ViewHint};
use syn::{BinOp, Expr};

// Match a row-major cell saved during reconstruction, or a selected graph edge.
impl Facts<'_> {
    fn flattened(&self) -> impl Iterator<Item = (&String, String, String)> {
        self.calls.iter().filter_map(|(dest, m)| {
            if m.method != "push" {
                return None;
            }
            let (Expr::Binary(mul), col) = plus(m.args.first()?)? else {
                return None;
            };
            if !matches!(mul.op, BinOp::Mul(_)) {
                return None;
            }
            Some((dest, name(&mul.left)?, name(col)?))
        })
    }
    pub fn table_pattern(&self, table: &str, square: bool, written: bool) -> Option<ViewHint> {
        for (v, expr) in &self.defs {
            let Expr::Index(i) = expr else { continue };
            let Some((base, cursor)) = access(&i.expr) else {
                continue;
            };
            if base != table || cursor != *v || !written {
                continue;
            }
            if let Some((end, _, _)) = self
                .stores
                .iter()
                .find(|(_, k, rhs)| k == v && integer(rhs, 1))
            {
                let mut h = hint("trie", "文字番号で次の頂点に進み、語末を記録");
                h.fields.insert("current", cursor);
                h.fields.insert("terminal", end.clone());
                return Some(h);
            }
        }
        for (dest, r, c) in self.flattened() {
            let at = |x: &str, y: &str| {
                self.matrices.iter().any(|(n, p)| {
                    n == table && matches!(p,Coordinates::Pair(row,col) if row==x&&col==y)
                })
            };
            if written && at(&r, &c) {
                let mut h = hint(
                    "grid",
                    "表のセルを更新し、行と列を一次元に変換して経路を記録",
                );
                h.fields.insert("path", dest.clone());
                h.fields.insert("row", r);
                h.fields.insert("column", c);
                return Some(h);
            }
            if square && !written {
                // Endpoints are assigned from the indices used to scan a matrix.
                let aliases = |n: &str| {
                    self.defs
                        .iter()
                        .filter(|(id, _)| id == n)
                        .filter_map(|(_, e)| name(e))
                        .collect::<Vec<_>>()
                };
                let rows = aliases(&r);
                let cols = aliases(&c);
                if !rows.iter().any(|a| cols.iter().any(|b| at(a, b))) {
                    continue;
                }
                if let Some((parent, _, _)) = self
                    .stores
                    .iter()
                    .find(|(a, _, _)| self.forest(a).is_some())
                {
                    let mut h = hint("graph", "辺の両端を調べ、集合を統合して採用した辺を記録");
                    h.fields.insert("chosen", dest.clone());
                    h.fields.insert("parent", parent.clone());
                    h.fields.insert("current", r);
                    h.fields.insert("other", c);
                    return Some(h);
                }
            }
        }
        None
    }
    pub fn sequence_pattern(&self, a: &str) -> Option<ViewHint> {
        for (base, i, rhs) in &self.stores {
            if base != a {
                continue;
            }
            if let Some((Expr::Index(l), Expr::Index(r))) = plus(rhs) {
                if name(&l.expr).as_deref() == Some(a)
                    && name(&r.expr).as_deref() == Some(a)
                    && traversal::child(&l.index, i, 1)
                    && traversal::child(&r.index, i, 2)
                {
                    let mut h = hint("heap", "左右の子の和を親に代入して区間和を更新");
                    h.fields.insert("current", i.clone());
                    h.fields.insert("segment", "true".into());
                    return Some(h);
                }
            }
        }
        for (out, m) in &self.calls {
            if m.method != "push" {
                continue;
            }
            let Some((values, cur)) = m.args.first().and_then(access) else {
                continue;
            };
            if values != a {
                continue;
            }
            for (n, rhs) in &self.defs {
                if *n != cur {
                    continue;
                }
                if let Some((next, index)) = access(rhs) {
                    if index == cur && self.stores.iter().any(|(arr, _, _)| arr == &next) {
                        if let Some(head) =
                            self.defs
                                .iter()
                                .find_map(|(id, e)| if *id == cur { name(e) } else { None })
                        {
                            let mut h = hint("chain", "次の添字をたどり、対応する値を順に取り出す");
                            h.fields.insert("next", next);
                            h.fields.insert("current", cur);
                            h.fields.insert("root", head);
                            h.fields.insert("order", out.clone());
                            return Some(h);
                        }
                    }
                }
            }
        }
        for (text, i, pattern, j) in &self.paired {
            if a != text || text == pattern {
                continue;
            }
            for (dest, rhs) in &self.defs {
                if dest != j {
                    continue;
                }
                let Expr::Index(index) = rhs else { continue };
                if super::minus_one(&index.index).and_then(name).as_ref() != Some(j) {
                    continue;
                }
                let Some(prefix) = name(&index.expr) else {
                    continue;
                };
                if !self.stores.iter().any(|(n, _, _)| *n == prefix) {
                    continue;
                }
                let mut h = hint("cells", "照合中の位置を接頭辞の長さに戻して比較を継続");
                h.fields.insert("current", i.clone());
                h.fields.insert("pattern", pattern.clone());
                h.fields.insert("prefix", prefix);
                h.fields.insert("matched", j.clone());
                return Some(h);
            }
        }
        None
    }
}
