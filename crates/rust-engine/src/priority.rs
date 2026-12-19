use super::*;
use std::{cmp::Reverse, collections::BinaryHeap};

// Store consecutive (priority, vertex) cells in heap order so every mutation
// remains a single, reversible VariableChanged event.
impl Machine<'_> {
    pub(super) fn min_pairs(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        unwrap: bool,
    ) -> Result<Option<Value>> {
        let s = m.span();
        self.note(name, None);
        if m.method == "len" && m.args.is_empty() {
            return Ok(Some(Value::Int((self.array(name, s)?.len() / 2) as i128)));
        }
        let insert = if m.method == "push" && !unwrap {
            let [Expr::Call(c)] = m.args.iter().collect::<Vec<_>>()[..] else {
                return Err(err(s, "Reverse((距離, 頂点)) が必要です"));
            };
            if !matches!(&*c.func,Expr::Path(p) if matches!(input::path(&p.path).as_str(),"Reverse"|"std::cmp::Reverse"))
                || c.args.len() != 1
            {
                return Err(err(s, "Reverse の引数を確認してください"));
            }
            Some(self.edge_pair(&c.args[0])?)
        } else if m.method == "pop" && m.args.is_empty() {
            None
        } else {
            return Err(err(s, "最小ヒープには push、pop、len、is_empty を使えます"));
        };
        let var = self.writable(name, s)?;
        let Value::Array(data) = &mut var.value else {
            return Err(err(s, "ヒープが必要です"));
        };
        if var.shape == Shape::Heap && !data.is_empty() {
            return Err(err(s, "整数とペアを混在できません"));
        }
        var.shape = Shape::MinPairs;
        let mut heap = BinaryHeap::from(
            data.as_chunks::<2>()
                .0
                .iter()
                .map(|pair| Reverse((pair[0], pair[1])))
                .collect::<Vec<_>>(),
        );
        let result = if let Some(pair) = insert {
            if data.len() + 2 > MAX_ARRAY {
                return Err(err(s, "優先度付きキューの上限は4,096組です"));
            }
            heap.push(Reverse(pair));
            None
        } else {
            let value = heap.pop();
            if unwrap && value.is_none() {
                return Err(err(s, "空のヒープです"));
            }
            value
                .filter(|_| unwrap)
                .map(|Reverse((d, u))| Value::Array(vec![d, u]))
        };
        *data = heap
            .into_vec()
            .into_iter()
            .flat_map(|Reverse((d, u))| [d, u])
            .collect();
        let value = Value::Array(data.clone());
        self.emit(
            s,
            Action::VariableChanged {
                name: name.into(),
                value,
            },
        )?;
        Ok(result)
    }
    pub(super) fn edge_pair(&mut self, e: &Expr) -> Result<(i128, i128)> {
        if let Expr::Tuple(t) = e {
            if t.elems.len() == 2 {
                return Ok((self.integer(&t.elems[0])?, self.integer(&t.elems[1])?));
            }
        }
        Err(err(e.span(), "整数2個のタプルが必要です"))
    }
    pub(super) fn priority_loop(
        &mut self,
        w: &syn::ExprWhile,
        pat: &Pat,
        call: &syn::ExprMethodCall,
        name: &str,
    ) -> Result<()> {
        let s = w.span();
        let Pat::TupleStruct(t) = pat else {
            unreachable!()
        };
        if t.elems.len() != 1 || !matches!(t.elems.first(),Some(Pat::Tuple(p)) if p.elems.len()==2)
        {
            return Err(err(s, "Reverse((d,u)) の形で指定してください"));
        }
        if self.variable(name, s)?.shape == Shape::Heap && !self.array(name, s)?.is_empty() {
            return Err(err(s, "ペアの最小ヒープが必要です"));
        }
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        loop {
            self.pending = flow::expression(&w.cond);
            self.note(name, None);
            let result = !self.array(name, s)?.is_empty();
            self.emit(w.cond.span(), Action::ConditionEvaluated { result })?;
            if !result {
                break;
            }
            let outer = self.guard.replace(self.events.len());
            self.pending = Inputs::default();
            let Some(Value::Array(values)) = self.min_pairs(call, name, true)? else {
                return Err(err(s, "空のヒープです"));
            };
            self.emit(s, Action::LoopIteration)?;
            self.scoped(
                &w.body,
                Some((&t.elems[0], values[1], Some(values[0]))),
                false,
            )?;
            if self.returning.is_none() {
                self.guard = outer;
            }
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
}
