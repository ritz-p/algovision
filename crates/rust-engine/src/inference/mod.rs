//! Derive renderer hints from the AST and the operations that actually ran.
//! Uncertain or ambiguous cases are left to the standard array/matrix renderer.
mod advanced;
mod facts;
mod lab;
mod patterns;
mod structures;
mod traversal;
use algovision_trace::{Action, Event, Value, ViewHint};
use facts::*;
use std::collections::HashMap;
use syn::{visit::Visit, BinOp, Block, Expr};

fn hint(mode: &'static str, reason: &'static str) -> ViewHint {
    ViewHint {
        mode,
        reason,
        fields: Default::default(),
    }
}
#[derive(Default)]
struct Observed {
    length: usize,
    pushed: bool,
    swap: bool,
    pop: bool,
    front: bool,
    other_remove: bool,
    compare: bool,
    write: bool,
    read: bool,
}
fn observe(events: &[&mut Event]) -> HashMap<String, Observed> {
    let mut result = HashMap::<String, Observed>::new();
    for event in events {
        match &event.action {
            Action::ArrayCreated { name, value, .. } => {
                let o = result.entry(name.clone()).or_default();
                if let Value::Array(values) = value {
                    o.length = values.len();
                }
            }
            Action::ArraySwap { name, .. } => result.entry(name.clone()).or_default().swap = true,
            Action::ArrayWrite { name, value, index } => {
                let o = result.entry(name.clone()).or_default();
                if value.is_none() {
                    o.length = o.length.saturating_sub(1);
                    o.pop = true
                } else {
                    if *index == o.length {
                        o.pushed = true;
                        o.length += 1;
                    }
                    o.write = true
                }
            }
            Action::ArrayRead { name, .. } => result.entry(name.clone()).or_default().read = true,
            Action::ArrayRemove { name, index, .. } => {
                let o = result.entry(name.clone()).or_default();
                o.length = o.length.saturating_sub(1);
                if *index == 0 {
                    o.front = true
                } else {
                    o.other_remove = true
                }
            }
            Action::Comparison { left, right, .. } => {
                for item in [left, right].into_iter().flatten() {
                    result.entry(item.name.clone()).or_default().compare = true
                }
            }
            _ => (),
        }
    }
    result
}

fn midpoint(expr: &Expr) -> Option<(String, String)> {
    // lo + (hi - lo) / 2, or (lo + hi) / 2
    if let Some((lo, Expr::Binary(div))) = plus(expr) {
        if let Expr::Binary(diff) = simple(&div.left) {
            if matches!(div.op, BinOp::Div(_))
                && integer(&div.right, 2)
                && matches!(diff.op, BinOp::Sub(_))
                && name(lo)? == name(&diff.right)?
            {
                return Some((name(lo)?, name(&diff.left)?));
            }
        }
    }
    if let Expr::Binary(div) = simple(expr) {
        if matches!(div.op, BinOp::Div(_)) && integer(&div.right, 2) {
            let (a, b) = plus(&div.left)?;
            return Some((name(a)?, name(b)?));
        }
    }
    None
}

fn minus_one(e: &Expr) -> Option<&Expr> {
    if let Expr::Binary(b) = simple(e) {
        if matches!(b.op, BinOp::Sub(_)) && integer(&b.right, 1) {
            return Some(simple(&b.left));
        }
    }
    None
}
fn sentinel(e: &Expr) -> bool {
    matches!(simple(e),Expr::Unary(u) if matches!(u.op,syn::UnOp::Neg(_)) && integer(&u.expr,1))
}
impl Facts<'_> {
    fn search(&self, array: &str) -> Option<ViewHint> {
        let equality = self.equalities.iter().find(|(a, _, _)| a == array);
        let (_, idx, target) =
            equality.or_else(|| self.orderings.iter().find(|(a, _, _)| a == array))?;
        let tree = [1, 2].iter().all(|offset| {
            self.defs
                .iter()
                .any(|(i, e)| i == idx && traversal::child(e, idx, *offset))
        });
        let range = self.defs.iter().find_map(|(i, e)| {
            if i != idx {
                return None;
            }
            let (mut lo, mut hi) = midpoint(e)?;
            let length = |id: &str| {
                self.defs.iter().any(|(n, rhs)| {
                    n == id
                        && receiver(minus_one(rhs).unwrap_or(rhs), "len").as_deref() == Some(array)
                })
            };
            if !length(&hi) && length(&lo) {
                std::mem::swap(&mut lo, &mut hi);
            }
            let inclusive = self.defs.iter().any(|(n, rhs)| {
                n == &hi
                    && minus_one(rhs).and_then(|r| receiver(r, "len")).as_deref() == Some(array)
            });
            let upper = length(&hi);
            let advances = self.defs.iter().any(|(n, e)| {
                n == &lo
                    && plus(e).is_some_and(|(a, b)| name(a).as_ref() == Some(idx) && integer(b, 1))
            });
            let shrinks = self.defs.iter().any(|(n, e)| {
                n == &hi
                    && (if inclusive {
                        minus_one(e).and_then(name)
                    } else {
                        name(e)
                    })
                    .as_ref()
                        == Some(idx)
            });
            if upper && advances && shrinks {
                Some((format!("{lo},{hi}"), inclusive))
            } else {
                None
            }
        });
        let found = self.defs.iter().find(|(n, e)| {
            equality.is_some()
                && n != idx
                && name(e).as_ref() == Some(idx)
                && self.defs.iter().any(|(k, init)| {
                    k == n && (receiver(init, "len").as_deref() == Some(array) || sentinel(init))
                })
        });
        let mut h = if tree {
            hint("tree", "比較した位置から 2i+1 と 2i+2 の子へ移動")
        } else if range.is_some() {
            hint("cells", "二分探索：中央の添字で比較し、上下の境界を更新")
        } else if found.is_some() {
            hint("cells", "配列の要素と探索値を比較して位置を記録")
        } else {
            return None;
        };
        h.fields.insert("current", idx.clone());
        h.fields.insert("target", target.clone());
        if let Some((hit, _)) = found {
            h.fields.insert("found", hit.clone());
        }
        if let Some((bounds, inclusive)) = range {
            if inclusive {
                h.fields.insert("inclusive", "true".into());
            }
            h.fields.insert("range", bounds);
        }
        if tree {
            if let Some(path) = self.push_of(idx) {
                h.fields.insert("path", path);
            }
        }
        Some(h)
    }
    fn infer(&self, n: &str, value: &Value, o: &Observed) -> Option<ViewHint> {
        if self.declarations.get(n) != Some(&1) {
            return None;
        }
        if let Value::Matrix { data, cols } = value {
            if o.read {
                if let Some(h) = self.table_pattern(n, data.len() / cols == *cols, o.write) {
                    return Some(h);
                }
            }
            if o.read && !o.write {
                if let Some(h) = self.neighbors(n, data, *cols) {
                    return Some(h);
                }
                if let Some(h) = self.traversal(n, data.len() / cols == *cols) {
                    return Some(h);
                }
            }
            return Some(hint("grid", "行・列を持つ二次元配列"));
        }
        if o.read && o.write {
            if let Some(h) = self.dynamic_tree(n).or_else(|| self.forest(n)) {
                return Some(h);
            }
        }
        if o.read {
            if let Some(h) = self.sequence_pattern(n) {
                return Some(h);
            }
        }
        if o.swap || o.pushed && o.pop {
            if let Some(h) = self.heap(n) {
                return Some(h);
            }
        }
        if o.swap {
            return Some(hint("bars", "要素同士の swap を実行"));
        }
        if o.compare && !o.write {
            if let Some(h) = self.search(n) {
                return Some(h);
            }
        }
        let push = o.pushed && self.calls.iter().any(|(a, m)| a == n && m.method == "push");
        if push && o.read && !o.pop && !o.front && !o.other_remove {
            if let Some(index) = self.queue_head(n) {
                let mut h = hint("queue", "先頭の添字を進め、末尾に追加");
                h.fields.insert("head", index);
                return Some(h);
            }
        }
        if push && o.pop && !o.front && !o.other_remove {
            return Some(hint("stack", "push で追加し、pop で末尾から取り出す"));
        }
        if push
            && o.front
            && !o.pop
            && !o.other_remove
            && self
                .calls
                .iter()
                .filter(|(a, m)| a == n && m.method == "remove")
                .all(|(_, m)| m.args.first().is_some_and(|e| integer(e, 0)))
        {
            return Some(hint("queue", "push で追加し、remove(0) で先頭から取り出す"));
        }
        None
    }
}

// Analyze each executed function against its own AST. Never join a helper's
// local variables with same-named bindings in the caller.
pub fn annotate(blocks: &HashMap<usize, &Block>, events: &mut [Event]) {
    // Resolve shadowed names by call ID and combine recursive invocations of
    // the same definition before inferring its local visualization hints.
    let mut stack = vec![blocks.get(&0).copied()];
    let mut groups: HashMap<usize, (&Block, Vec<&mut Event>)> = HashMap::new();
    for event in events {
        match &event.action {
            Action::FunctionEntered { id, .. } => stack.push(blocks.get(id).copied()),
            Action::FunctionReturned { .. } => {
                stack.pop();
            }
            _ => {
                // Local closures own their expressions and have no borrowed function block.
                let Some(block) = stack.last().copied().flatten() else {
                    continue;
                };
                let key = block.brace_token.span.open().byte_range().start;
                groups
                    .entry(key)
                    .or_insert_with(|| (block, vec![]))
                    .1
                    .push(event);
            }
        }
    }
    for (block, group) in groups.into_values() {
        annotate_function(block, group);
    }
}
fn annotate_function(block: &Block, mut events: Vec<&mut Event>) {
    let mut facts = Facts::default();
    facts.visit_block(block);
    for event in &mut events {
        if let Action::LoopStarted { depth } = &mut event.action {
            if let Some(d) = facts.loops.get(&(event.at.line, event.at.column)) {
                *depth = *d;
            }
        }
    }
    // Bound the work of joining structural relationships on unusually large inputs.
    if facts.defs.len()
        + facts.stores.len()
        + facts.matrices.len()
        + facts.calls.len()
        + facts.paired.len()
        > 384
    {
        return;
    }
    let lab = facts.lab();
    let advanced = if facts.binaries.len() <= 256 {
        facts.advanced()
    } else {
        None
    };
    let observed = observe(&events);
    for event in events {
        if let Action::ArrayCreated {
            name, value, hint, ..
        } = &mut event.action
        {
            if let Some(o) = observed.get(name) {
                if let Some((target, view)) = &lab {
                    if name == target && hint.is_none() {
                        *hint = Some(view.clone());
                        continue;
                    }
                }
                if let Some((target, mode, reason, fields)) = &advanced {
                    if hint.is_none() && name == target && facts.declarations.get(name) == Some(&1)
                    {
                        *hint = Some(ViewHint {
                            mode,
                            reason,
                            fields: fields.clone(),
                        });
                        continue;
                    }
                }
                if hint.is_none() {
                    *hint = facts.infer(name, value, o)
                }
            }
        }
    }
}
