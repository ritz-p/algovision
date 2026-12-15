//! Derive renderer hints from the AST and the operations that actually ran.
//! Uncertain or ambiguous cases are left to the standard array/matrix renderer.
mod facts;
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
// A helper's local array can have the same name as an unrelated variable in main.
fn main_events<T: std::borrow::Borrow<Event>>(
    events: impl Iterator<Item = T>,
) -> impl Iterator<Item = T> {
    let mut depth = 0;
    events.filter(move |e| match &e.borrow().action {
        Action::FunctionEntered { .. } => {
            depth += 1;
            false
        }
        Action::FunctionReturned { .. } => {
            depth -= 1;
            false
        }
        _ => depth == 0,
    })
}
fn observe(events: &[Event]) -> HashMap<String, Observed> {
    let mut result = HashMap::<String, Observed>::new();
    for event in main_events(events.iter()) {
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
            let (lo, hi) = midpoint(e)?;
            let upper = self
                .defs
                .iter()
                .any(|(n, rhs)| n == &hi && receiver(rhs, "len").as_deref() == Some(array));
            let advances = self.defs.iter().any(|(n, e)| {
                n == &lo
                    && plus(e).is_some_and(|(a, b)| name(a).as_ref() == Some(idx) && integer(b, 1))
            });
            let shrinks = self
                .defs
                .iter()
                .any(|(n, e)| n == &hi && name(e).as_ref() == Some(idx));
            if upper && advances && shrinks {
                Some(format!("{lo},{hi}"))
            } else {
                None
            }
        });
        let found = self.defs.iter().find(|(n, e)| {
            equality.is_some()
                && n != idx
                && name(e).as_ref() == Some(idx)
                && self
                    .defs
                    .iter()
                    .any(|(k, init)| k == n && receiver(init, "len").as_deref() == Some(array))
        });
        let mut h = if tree {
            hint("tree", "比較した位置から 2i+1 と 2i+2 の子へ移動")
        } else if range.is_some() {
            hint("cells", "配列の長さを上限に中央の添字で比較")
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
        if let Some(bounds) = range {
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
            if o.read && !o.write {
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

pub fn annotate(block: &Block, events: &mut [Event]) {
    let mut facts = Facts::default();
    facts.visit_block(block);
    // Bound the work of joining structural relationships on unusually large inputs.
    if facts.defs.len() + facts.stores.len() + facts.matrices.len() + facts.calls.len() > 384 {
        return;
    }
    let mut observed = observe(events);
    for event in main_events(events.iter_mut()) {
        if let Action::ArrayCreated {
            name, value, hint, ..
        } = &mut event.action
        {
            if let Some(o) = observed.remove(name) {
                *hint = facts.infer(name, value, &o)
            }
        }
    }
}
