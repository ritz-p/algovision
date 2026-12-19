use super::*;
use syn::ExprMethodCall;

#[derive(Clone)]
pub(super) struct Windows {
    source: String,
    count: usize,
    cursor: std::rc::Rc<std::cell::Cell<usize>>,
    size: usize,
    width: usize,
    shape: Shape,
    owner: usize,
    saved: Option<std::rc::Rc<Vec<i128>>>,
}
impl Frame {
    // Preserve a borrowed binding before a same-scope let replaces its name.
    pub(super) fn preserve_windows(&mut self, name: &str) {
        let Some(var) = self.vars.get(name) else {
            return;
        };
        let (Value::Array(data) | Value::Matrix { data, .. }) = &var.value else {
            return;
        };
        let mut copy = None;
        for w in self
            .windows
            .values_mut()
            .filter(|w| w.owner == self.id && w.source == name && w.saved.is_none())
        {
            w.saved = Some(
                copy.get_or_insert_with(|| std::rc::Rc::new(data.clone()))
                    .clone(),
            );
        }
    }
}
impl Machine<'_> {
    fn sequence_layout(&self, name: &str, s: Span) -> Option<(usize, usize, Shape)> {
        let v = self.variable(name, s).ok()?;
        let (n, w) = match (&v.value, &v.shape) {
            (
                Value::Array(a),
                Shape::Plain
                | Shape::Reference
                | Shape::Chars
                | Shape::RefCharItems
                | Shape::RefItems
                | Shape::Bools
                | Shape::Deque
                | Shape::EmptyDeque,
            ) => (a.len(), 1),
            (
                Value::Array(a),
                Shape::TupleVec(w) | Shape::RefTupleItems(w) | Shape::TupleDeque(w),
            ) if *w > 0 => (a.len() / w, *w),
            (Value::Matrix { data, cols }, Shape::Pairs | Shape::Tuples) if *cols > 0 => {
                (data.len() / cols, *cols)
            }
            _ => return None,
        };
        Some((n, w, v.shape.clone()))
    }
    pub(super) fn sequence_lookup(
        &mut self,
        m: &ExprMethodCall,
        dest: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        let s = m.span();
        let op = m.method.to_string();
        if !matches!(op.as_str(), "get" | "last" | "first")
            || m.args.len() != usize::from(op == "get")
        {
            return Ok(None);
        }
        let receiver = match &*m.receiver {
            Expr::MethodCall(it) if op == "last" && it.method == "iter" && it.args.is_empty() => {
                &*it.receiver
            }
            expr => expr,
        };
        let Ok(name) = ident(receiver) else {
            return Ok(None);
        };
        let Some((len, width, kind)) = self.sequence_layout(&name, s) else {
            return Ok(None);
        };
        let tuple = kind.tuple_width().is_some() || matches!(kind, Shape::Pairs | Shape::Tuples);
        let i = match op.as_str() {
            "last" => len.saturating_sub(1),
            "first" => 0,
            _ => self.index(&m.args[0])?,
        };
        self.note(&name, None);
        if let Some(d) = dest {
            *d = match kind {
                Shape::Chars | Shape::RefCharItems => Shape::RefCharOption,
                Shape::Bools => Shape::RefBoolOption,
                _ if tuple => Shape::RefTupleOption(width),
                _ => Shape::RefOption,
            };
        }
        Ok(Some(if i >= len {
            Value::Optional(None)
        } else if tuple {
            let row = if kind.tuple_width().is_some() {
                self.sequence_tuple(&name, i, s)?
            } else {
                self.tuple_row(&name, i, s)?
            };
            Value::SomeTuple(row)
        } else {
            Value::Optional(Some(self.iter_read(&name, i, s)?))
        }))
    }
    pub(super) fn is_sequence_get(&self, m: &ExprMethodCall) -> bool {
        m.method == "get"
            && ident(&m.receiver).is_ok_and(|n| {
                self.sequence_layout(&n, m.span()).is_some()
                    || self.variable(&n, m.span()).is_ok_and(
                        |v| matches!(&v.value,Value::Composite(c) if c.form==Form::Vector),
                    )
            })
    }
    pub(super) fn window_source(&mut self, e: &Expr) -> Result<Option<Windows>> {
        if let Ok(n) = ident(e) {
            for f in self.frames[self.base..].iter().rev() {
                if let Some(w) = f.windows.get(&n) {
                    return Ok(Some(w.clone()));
                }
                if f.vars.contains_key(&n) {
                    break;
                }
            }
        }
        let Expr::MethodCall(m) = e else {
            return Ok(None);
        };
        if m.method != "windows" || m.args.len() != 1 {
            return Ok(None);
        }
        let source = ident(&m.receiver)?;
        let size = self.index(&m.args[0])?;
        if size == 0 {
            return Err(err(m.span(), "windows の幅には正の整数が必要です"));
        }
        let (len, width, shape) = self
            .sequence_layout(&source, m.span())
            .ok_or_else(|| err(m.span(), "windows には一次元配列またはタプル配列が必要です"))?;
        let owner = self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(&source))
            .unwrap()
            .id;
        let count = len.checked_sub(size).map_or(0, |d| d + 1);
        Ok(Some(Windows {
            source,
            size,
            width,
            shape,
            count,
            cursor: Default::default(),
            owner,
            saved: None,
        }))
    }
    fn read_window(&mut self, w: &Windows, i: usize, s: Span) -> Result<(Value, Shape)> {
        let start = i * w.width;
        let mut frames = self.frames[self.base..]
            .iter()
            .rev()
            .filter(|f| f.vars.contains_key(&w.source));
        let saved = if let Some(data) = &w.saved {
            Some(data.as_slice())
        } else if frames.next().is_some_and(|f| f.id == w.owner) {
            None
        } else {
            let v = frames
                .find(|f| f.id == w.owner)
                .and_then(|f| f.vars.get(&w.source));
            match v.map(|v| &v.value) {
                Some(Value::Array(a) | Value::Matrix { data: a, .. }) => Some(a.as_slice()),
                _ => return Err(err(s, "windows の元の配列がありません")),
            }
        };
        let mut data = Vec::new();
        let mut cells = Vec::new();
        if let Some(saved) = saved {
            data.extend_from_slice(
                saved
                    .get(start..start + w.width * w.size)
                    .ok_or_else(|| err(s, "windows の範囲外です"))?,
            );
        } else {
            for j in start..start + w.width * w.size {
                data.push(self.iter_read(&w.source, j, s)?);
                cells.push(std::mem::take(&mut self.pending.inputs));
            }
        }
        self.pending.cells = cells;
        let value = if matches!(w.shape, Shape::Pairs | Shape::Tuples) {
            Value::Matrix {
                data,
                cols: w.width,
            }
        } else {
            Value::Array(data)
        };
        Ok((value, w.shape.clone()))
    }
    pub(super) fn window_loop(
        &mut self,
        w: Windows,
        f: &syn::ExprForLoop,
        indexed: bool,
    ) -> Result<()> {
        let s = f.span();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        let start = w.cursor.replace(w.count);
        for (ordinal, i) in (start..w.count).enumerate() {
            self.pending = Inputs::default();
            self.emit(s, Action::LoopIteration)?;
            let (value, shape) = self.read_window(&w, i, s)?;
            self.value_body(f, value, indexed.then_some(ordinal), false, shape)?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn window_method(&mut self, m: &ExprMethodCall) -> Result<Option<Value>> {
        let op = m.method.to_string();
        let s = m.span();
        if !matches!(
            op.as_str(),
            "any" | "all" | "count" | "len" | "sum" | "collect" | "min" | "max"
        ) {
            return Ok(None);
        }
        let (source, closure) = if op == "any" || op == "all" {
            (&*m.receiver, m.args.first())
        } else if let Expr::MethodCall(a) = &*m.receiver {
            if a.method == "map" && a.args.len() == 1 {
                (&*a.receiver, a.args.first())
            } else {
                (&*m.receiver, None)
            }
        } else {
            (&*m.receiver, None)
        };
        let Some(w) = self.window_source(source)? else {
            return Ok(None);
        };
        let start = w.cursor.get();
        let remaining = (w.count - start) as i128;
        if !matches!(op.as_str(), "any" | "all" | "len") {
            w.cursor.set(w.count);
        }
        if m.args.is_empty() && (op == "len" || closure.is_none() && op == "count") {
            self.note(&w.source, None);
            return Ok(Some(Value::Int(remaining)));
        }
        let Some(Expr::Closure(c)) = closure else {
            return Err(err(s, "windows には map または条件が必要です"));
        };
        if c.inputs.len() != 1 || m.args.len() != usize::from(op == "any" || op == "all") {
            return Err(err(s, "windows の引数が不正です"));
        }
        let mut items = Vec::new();
        let mut cells = Vec::new();
        let mut total = 0i128;
        let mut outer = std::mem::take(&mut self.pending);
        for i in start..w.count {
            if op == "any" || op == "all" {
                w.cursor.set(i + 1);
            }
            let (v, shape) = self.read_window(&w, i, s)?;
            self.push_shaped_item(&c.inputs[0], v, shape)?;
            let val = self.eval(&c.body)?;
            self.leave_binding(c.body.span())?;
            let deps = std::mem::replace(&mut self.pending, outer);
            self.merge_inputs(&deps);
            if op == "any" || op == "all" {
                let Value::Bool(result) = val else {
                    return Err(err(s, "条件には bool が必要です"));
                };
                self.emit(c.body.span(), Action::ConditionEvaluated { result })?;
                if result == (op == "any") {
                    return Ok(Some(val));
                }
            } else if op != "count" {
                let n = eval::int(val, s)?;
                if op == "sum" {
                    total += n;
                    if !(MIN_INT..=MAX_INT).contains(&total) {
                        return Err(err(s, "合計の範囲超過です"));
                    }
                }
                if op == "collect" {
                    cells.push(deps.inputs);
                }
                items.push(n);
            }
            outer = std::mem::take(&mut self.pending);
        }
        self.pending = outer;
        if op == "collect" {
            self.pending.cells = cells;
        }
        Ok(Some(match op.as_str() {
            "any" | "all" => Value::Bool(op == "all"),
            "count" => Value::Int(remaining),
            "collect" => Value::Array(items),
            "sum" => Value::Int(total),
            "min" => Value::Optional(items.into_iter().min()),
            "max" => Value::Optional(items.into_iter().max()),
            _ => return Err(err(s, "windows の終端操作が不正です")),
        }))
    }
}
