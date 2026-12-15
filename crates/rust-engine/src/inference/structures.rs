use super::{facts::*, hint, traversal, ViewHint};
use syn::{BinOp, Expr};

impl Facts<'_> {
    fn aliases(&self, source: &str) -> impl Iterator<Item = &String> {
        let input = source.to_string();
        self.defs
            .iter()
            .filter_map(move |(var, rhs)| (name(rhs).as_ref() == Some(&input)).then_some(var))
    }
    pub fn dynamic_tree(&self, keys: &str) -> Option<ViewHint> {
        for (base, cur, target) in &self.orderings {
            if base != keys {
                continue;
            }
            let mut links = vec![];
            for (dest, rhs) in &self.defs {
                if dest != cur {
                    continue;
                }
                if let Some((link, index)) = access(rhs) {
                    if index == *cur
                        && !links.contains(&link)
                        && self.stores.iter().any(|(a, _, _)| *a == link)
                    {
                        links.push(link);
                    }
                }
            }
            if links.len() != 2 {
                continue;
            }
            let root = self
                .defs
                .iter()
                .find_map(|(dest, rhs)| if dest == cur { name(rhs) } else { None })?;
            let mut view = hint("linked", "キーを比較し、左右の子の添字をたどって接続を更新");
            view.fields.insert("left", links[0].clone());
            view.fields.insert("right", links[1].clone());
            if let Some((colors, _, _)) = self.stores.iter().find(|(a, index, val)| {
                index == &root
                    && integer(val, 0)
                    && self
                        .stores
                        .iter()
                        .any(|(other, _, val)| a == other && integer(val, 1))
            }) {
                view.fields.insert("red", colors.clone());
                view.reason = "左右の接続と根の色を更新する二分探索木";
            }
            view.fields.insert("root", root);
            view.fields.insert("current", cur.clone());
            view.fields.insert("target", target.clone());
            // The operation table is read as [row][1] for the key and [row][0] for the command.
            for (dest, rhs) in &self.defs {
                if dest != target {
                    continue;
                }
                if let Expr::Index(i) = rhs {
                    if let Some((table, row)) = access(&i.expr) {
                        if integer(&i.index, 1) {
                            view.fields.insert("operations", table);
                            view.fields.insert("row", row);
                        }
                    }
                }
            }
            return Some(view);
        }
        None
    }
    pub fn forest(&self, a: &str) -> Option<ViewHint> {
        let cursor = self.defs.iter().find_map(|(dest, rhs)| {
            let (base, index) = access(rhs)?;
            (base == a && index == *dest).then_some(dest)
        })?;
        if !self
            .stores
            .iter()
            .any(|(base, _, value)| base == a && name(value).as_ref() == Some(cursor))
        {
            return None;
        }
        let mut v = hint("forest", "親の添字を繰り返したどり、根に直接つなぎ直す");
        v.fields.insert("current", cursor.clone());
        Some(v)
    }
    pub fn heap(&self, a: &str) -> Option<ViewHint> {
        for (base, call) in &self.calls {
            if base != a || call.method != "swap" {
                continue;
            }
            let Some(i) = call.args.first().and_then(name) else {
                continue;
            };
            let Some(j) = call.args.last().and_then(name) else {
                continue;
            };
            if self
                .defs
                .iter()
                .any(|(k, rhs)| k == &j && traversal::child(rhs, &i, 1))
            {
                let mut view = hint("heap", "親と 2i+1 または隣の子を比較して交換");
                view.fields.insert("current", i);
                return Some(view);
            }
        }
        None
    }
    pub fn topology(&self, u: &str, v: &str, frontier: &str) -> Option<ViewHint> {
        let (degree, _, _) = self.stores.iter().find(|(a, i, rhs)| {
            if i != v {
                return false;
            }
            let Expr::Binary(b) = rhs else { return false };
            matches!(b.op, BinOp::Sub(_))
                && integer(&b.right, 1)
                && access(&b.left) == Some((a.clone(), i.clone()))
        })?;
        let order = self.push_of(u)?;
        let mut h = hint("graph", "入次数を減らし、待機列から順に頂点を取り出す");
        h.fields.insert("degree", degree.clone());
        h.fields.insert("order", order);
        h.fields.insert("frontier", frontier.into());
        h.fields.insert("current", u.into());
        Some(h)
    }
    pub fn spanning(&self, matrix: &str, u: &str, v: &str) -> Option<ViewHint> {
        // Both endpoints of a candidate edge are saved, then used in a parent link.
        let weight = self.defs.iter().find_map(|(dest, rhs)| {
            let Expr::Index(i) = rhs else { return None };
            (access(&i.expr) == Some((matrix.into(), u.into())) && name(&i.index)?.as_str() == v)
                .then_some(dest)
        })?;
        for b in self.aliases(v) {
            let Some((seen, _, _)) = self
                .stores
                .iter()
                .find(|(_, i, val)| i == b && integer(val, 1))
            else {
                continue;
            };
            let (links, _, _) = self.stores.iter().find(|(_, i, val)| {
                i == b && self.aliases(u).any(|a| Some(a) == name(val).as_ref())
            })?;
            let total = self.defs.iter().find_map(|(dest, rhs)| {
                let (l, r) = plus(rhs)?;
                (name(l).as_ref() == Some(dest)
                    && self.aliases(weight).any(|a| Some(a) == name(r).as_ref()))
                .then_some(dest)
            })?;
            let mut h = hint("graph", "候補の両端を保存し、接続した辺の重みを累積");
            h.fields.insert("spanning", links.clone());
            h.fields.insert("seen", seen.clone());
            h.fields.insert("total", total.clone());
            h.fields.insert("current", b.clone());
            return Some(h);
        }
        None
    }
}
