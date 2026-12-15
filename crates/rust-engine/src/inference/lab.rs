//! Small expression patterns. A name in a pattern binds an identifier, not
//! a source spelling. Reuse the binding across all equations of a rule.
use super::*;
use std::collections::BTreeMap;
type Names = BTreeMap<String, String>;
fn bind(names: &mut Names, key: String, id: String) -> bool {
    if let Some(bound) = names.get(&key) {
        return bound == &id;
    }
    // Different roles must not be satisfied by replaying the same equation.
    if names.values().any(|value| value == &id) {
        return false;
    }
    names.insert(key, id);
    true
}
fn same(pattern: &Expr, actual: &Expr, names: &mut Names) -> bool {
    match (simple(pattern), simple(actual)) {
        (Expr::Path(_), Expr::Path(_)) => {
            matches!((name(pattern),name(actual)),(Some(k),Some(v)) if bind(names,k.clone(),v.clone()))
        }
        (Expr::Lit(p), a) => {
            matches!(&p.lit,syn::Lit::Int(i) if i.base10_parse::<usize>().is_ok_and(|n|integer(a,n)))
        }
        (Expr::Index(p), Expr::Index(a)) => {
            same(&p.expr, &a.expr, names) && same(&p.index, &a.index, names)
        }
        (Expr::Binary(p), Expr::Binary(a)) => {
            std::mem::discriminant(&p.op) == std::mem::discriminant(&a.op)
                && same(&p.left, &a.left, names)
                && same(&p.right, &a.right, names)
        }
        (Expr::Assign(p), Expr::Assign(a)) => {
            same(&p.left, &a.left, names) && same(&p.right, &a.right, names)
        }
        (Expr::MethodCall(p), Expr::MethodCall(a)) => {
            p.method == a.method
                && p.args.len() == a.args.len()
                && same(&p.receiver, &a.receiver, names)
                && p.args.iter().zip(&a.args).all(|(l, r)| same(l, r, names))
        }
        _ => false,
    }
}
struct Rule {
    id: &'static str,
    mode: &'static str,
    reason: &'static str,
    roles: &'static [&'static str],
    patterns: &'static [&'static str],
}
const CROSS:&str="cross=(data[b][0]-data[a][0])*(data[c][1]-data[a][1])-(data[b][1]-data[a][1])*(data[c][0]-data[a][0])";
const RULES: &[Rule] = &[
    Rule {
        id: "mincost",
        mode: "graph",
        reason: "残余容量を更新し、最短路の単価と増分を掛けて累計",
        roles: &[
            "residual", "cost", "price", "total", "delta", "path", "dist", "sink", "current",
            "other",
        ],
        patterns: &[
            "price+=delta*dist[sink]",
            "alt=dist[current]+cost[current][other]",
            "residual[current][other]-=delta",
            "residual[other][current]+=delta",
            "residual=data",
            "total+=delta",
            "path.push(current)",
        ],
    },
    Rule {
        id: "matching",
        mode: "graph",
        reason: "辺から交互路を復元し、左右の対応を同時に更新",
        roles: &["left", "right", "path", "total", "current", "other"],
        patterns: &[
            "path.push(n+other)",
            "path.push(parent[other])",
            "other=left[parent[other]]",
            "data[current][other]>0",
            "left[a]=b",
            "right[b]=a",
            "total+=1",
        ],
    },
    Rule {
        id: "lca",
        mode: "grid",
        reason: "2 の累乗ごとに祖先を合成し、2 頂点を引き上げる",
        roles: &["parent", "depth", "a", "b", "answer", "current"],
        patterns: &[
            "data[current][v]=data[current-1][data[current-1][v]]",
            "depth[v]=depth[parent[v]]+1",
            "a=data[current][a]",
            "b=data[current][b]",
            "answer=parent[a]",
        ],
    },
    Rule {
        id: "bitdp",
        mode: "cells",
        reason: "未使用ビットを立てた状態へ費用を加えて遷移",
        roles: &["cost", "worker", "job", "current", "next", "candidate"],
        patterns: &[
            "next=current|(1<<job)",
            "candidate=data[current]+cost[worker][job]",
            "data[next]=candidate",
        ],
    },
    Rule {
        id: "hull",
        mode: "grid",
        reason: "3 点の外積から向きを調べ、末尾の点を除去",
        roles: &["hull", "a", "b", "c", "cross", "pass"],
        patterns: &[CROSS, "hull.push(c)", "hull.pop()", "pass==1"],
    },
    Rule {
        id: "intersection",
        mode: "grid",
        reason: "端点の外積の符号と包囲矩形の重なりで交差判定",
        roles: &["side", "a", "b", "c", "cross", "hit"],
        patterns: &[
            CROSS,
            "side.push(cross)",
            "hit=overlap&&side[0]*side[1]<=0&&side[2]*side[3]<=0",
        ],
    },
    Rule {
        id: "closest",
        mode: "grid",
        reason: "2 座標の差の二乗和を最小化",
        roles: &["a", "b", "i", "j", "squared", "best"],
        patterns: &[
            "dx=data[i][0]-data[j][0]",
            "dy=data[i][1]-data[j][1]",
            "squared=dx*dx+dy*dy",
            "best=squared",
            "a=i",
            "b=j",
        ],
    },
    Rule {
        id: "manacher",
        mode: "cells",
        reason: "対称な位置の半径を再利用して両端を照合",
        roles: &["radius", "center", "best", "current", "limit"],
        patterns: &[
            "radius[current]=radius[2*center-current]",
            "data[current-radius[current]-1]==data[current+radius[current]+1]",
            "radius[current]=limit-current",
            "radius[current]>radius[best]",
        ],
    },
    Rule {
        id: "suffix",
        mode: "cells",
        reason: "異なる開始位置から先頭一致を調べ、接尾辞の順序を交換",
        roles: &["sa", "a", "b", "current"],
        patterns: &[
            "data[a+current]==data[b+current]",
            "a=sa[j-1]",
            "b=sa[j]",
            "sa.swap(j-1,j)",
        ],
    },
    Rule {
        id: "aho",
        mode: "grid",
        reason: "失敗リンクの出力を併合し、複数パターンを同時照合",
        roles: &[
            "fail", "output", "state", "text", "hits", "current", "patterns", "size",
        ],
        patterns: &[
            "output[v]=output[v]|output[fail[v]]",
            "fail[v]=data[f][c]",
            "state=fail[state]",
            "state=data[state][c]",
            "c=text[current]",
            "c=patterns[p][j]",
            "hits.push(current)",
            "data[u][c]=size",
        ],
    },
];
impl Facts<'_> {
    fn match_rule(&self, rule: &Rule) -> Option<Names> {
        let mut names = Names::new();
        for source in rule.patterns {
            let p = syn::parse_str::<Expr>(source).ok()?;
            if let Expr::Assign(a) = &p {
                if let Some(key) = name(&a.left) {
                    names = self.defs.iter().find_map(|(n, e)| {
                        let mut next = names.clone();
                        (bind(&mut next, key.clone(), n.clone()) && same(&a.right, e, &mut next))
                            .then_some(next)
                    })?;
                    continue;
                }
            }
            names = self.expressions.iter().find_map(|e| {
                if std::mem::discriminant(&p) != std::mem::discriminant(*e) {
                    return None;
                }
                let mut next = names.clone();
                same(&p, e, &mut next).then_some(next)
            })?;
        }
        Some(names)
    }
    pub(super) fn lab(&self) -> Option<(String, ViewHint)> {
        if self.expressions.len() > 512 || self.declarations.len() < 3 {
            return None;
        }
        RULES.iter().find_map(|rule| {
            let mut names = self.match_rule(rule)?;
            let data = names.remove("data")?;
            if self.declarations.get(&data) != Some(&1) {
                return None;
            }
            let mut h = hint(rule.mode, rule.reason);
            h.fields.insert("algorithm", rule.id.into());
            for &role in rule.roles {
                h.fields.insert(role, names.remove(role)?);
            }
            Some((data, h))
        })
    }
}
