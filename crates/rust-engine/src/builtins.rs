//! Pure standard-library operations. Imports never load external Rust code.
use super::*;
use syn::ExprMethodCall;

fn ready(e: &Expr, vm: &Machine<'_>, declared_pi: bool) -> Result<bool> {
    Ok(match e {
        Expr::Lit(_) => true,
        Expr::Path(p) if declared_pi && p.path.is_ident("PI") => vm.constants.contains_key("PI"),
        Expr::Path(p) => numeric::constant(&p.path).is_some() || vm.constant(&p.path).is_some(),
        Expr::Unary(u) => ready(&u.expr, vm, declared_pi)?,
        Expr::Binary(b) => ready(&b.left, vm, declared_pi)? && ready(&b.right, vm, declared_pi)?,
        Expr::Paren(p) => ready(&p.expr, vm, declared_pi)?,
        Expr::Cast(c) => ready(&c.expr, vm, declared_pi)?,
        _ => return Err(err(e.span(), "定数にはリテラルと定数式を指定してください")),
    })
}

impl Machine<'_> {
    pub(super) fn enclosing_constant(&self, name: &str, at: Span) -> Option<&Frame> {
        let pos = at.byte_range().start;
        self.frames[..self.base].iter().rev().find(|f| {
            f.constant_scopes
                .get(name)
                .is_some_and(|scope| scope.contains(&pos))
        })
    }
    pub(super) fn constant(&self, p: &syn::Path) -> Option<Value> {
        if let Some(id) = p.get_ident() {
            let name = id.to_string();
            if self.frames[self.base..]
                .iter()
                .any(|f| f.vars.contains_key(&name))
            {
                return None;
            }
            if let Some(f) = self.enclosing_constant(&name, id.span()) {
                return Some(f.vars.get(&name)?.value.clone());
            }
            if let Some(value) = self.constants.get(&name) {
                return Some(value.clone());
            }
            if name == "PI" {
                return Some(Value::Float(std::f64::consts::PI));
            }
        } else if let Some(name) = input::path(p).strip_prefix("crate::") {
            return self.constants.get(name).cloned();
        } else if matches!(
            input::path(p).as_str(),
            "std::f64::consts::PI" | "f64::consts::PI" | "core::f64::consts::PI"
        ) {
            return Some(Value::Float(std::f64::consts::PI));
        }
        None
    }

    pub(super) fn load_constants(&mut self, file: &syn::File) -> Result<()> {
        let mut todo = file
            .items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Const(c) = item {
                    Some(c)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let declared_pi = todo.iter().any(|c| c.ident == "PI");
        // Resolve forward references without recursively expanding named constants.
        while !todo.is_empty() {
            let before = todo.len();
            let mut next = vec![];
            for c in todo {
                if !ready(&c.expr, self, declared_pi)? {
                    next.push(c);
                    continue;
                }
                let hint = scalars::binding_hint(&c.ty);
                let value = self.eval_with_hint(&c.expr, hint.as_deref())?;
                if let Some(ty) = hint.as_deref().and_then(scalars::IntType::named) {
                    self.constant_types.insert(c.ident.to_string(), ty);
                }
                let valid = match (&value, &*c.ty) {
                    (Value::Int(_), ty) => calls::integer_type(ty),
                    (Value::Float(_), syn::Type::Path(p)) => p.path.is_ident("f64"),
                    (Value::Bool(_), syn::Type::Path(p)) => p.path.is_ident("bool"),
                    (Value::Character(_), syn::Type::Path(p)) => p.path.is_ident("char"),
                    _ => false,
                };
                if !valid || self.constants.insert(c.ident.to_string(), value).is_some() {
                    return Err(err(c.span(), "定数名の重複または定数の型が不正です"));
                }
            }
            if before == next.len() {
                return Err(err(next[0].span(), "定数の循環参照または未定義の定数です"));
            }
            todo = next;
        }
        Ok(())
    }

    pub(super) fn integer_range(
        &mut self,
        e: &Expr,
    ) -> Result<Option<Box<dyn Iterator<Item = i128>>>> {
        let mut adapters = Vec::new();
        let mut cur = e;
        loop {
            match cur {
                Expr::Paren(p) => cur = &p.expr,
                Expr::MethodCall(m)
                    if (m.args.is_empty() && (m.method == "rev" || m.method == "into_iter"))
                        || (m.method == "step_by" && m.args.len() == 1) =>
                {
                    adapters.push(m);
                    cur = &m.receiver;
                }
                _ => break,
            }
        }
        let Expr::Range(r) = cur else { return Ok(None) };
        let Some(start) = &r.start else {
            return Err(err(e.span(), "範囲の始点と終点が必要です"));
        };
        let mut first = self.integer(start)?;
        let end = match &r.end {
            Some(end) => {
                self.integer(end)? + i128::from(matches!(r.limits, syn::RangeLimits::Closed(_)))
            }
            None => MAX_INT + 1,
        };
        let mut count = end
            .checked_sub(first)
            .ok_or_else(|| err(r.span(), "整数の実行範囲を超えました"))?
            .max(0);
        let mut stride = 1;
        // Apply adapters inside out. Only scale a stride when two points remain,
        // so it never exceeds the original range even for repeated large steps.
        for m in adapters.into_iter().rev() {
            if m.method == "rev" {
                if r.end.is_none() {
                    return Err(err(r.span(), "上限のない範囲を反転できません"));
                }
                if count > 0 {
                    first += (count - 1) * stride;
                }
                stride = -stride;
            } else if m.method == "step_by" {
                let step = self.index(&m.args[0])? as i128;
                if step == 0 {
                    return Err(err(m.span(), "刻み幅は正数です"));
                }
                if count > 0 {
                    count = 1 + (count - 1) / step;
                }
                if count > 1 {
                    stride *= step;
                }
            }
        }
        Ok(Some(Box::new((0..count).map(move |i| first + i * stride))))
    }
    pub(super) fn range_method(
        &mut self,
        m: &ExprMethodCall,
        hint: Option<&str>,
        shape: Option<&mut Shape>,
    ) -> Result<Option<Value>> {
        if !m.args.is_empty()
            || !matches!(m.method.to_string().as_str(), "collect" | "sum" | "count")
        {
            return Ok(None);
        }
        let Some(range) = self.integer_range(&m.receiver)? else {
            return Ok(None);
        };
        let s = m.span();
        if m.method == "collect" {
            let data = self.bounded_range(range, s)?;
            let kind = m
                .turbofish
                .as_ref()
                .and_then(|a| a.args.first())
                .and_then(|a| match a {
                    syn::GenericArgument::Type(syn::Type::Path(p)) => Some(input::path(&p.path)),
                    _ => None,
                });
            // Vec<T> annotations normally supply T as a scalar parsing hint.
            let inferred = hint.filter(|name| {
                matches!(
                    name.strip_prefix("std::collections::").unwrap_or(name),
                    "HashSet" | "BTreeSet" | "VecDeque"
                )
            });
            let (v, k) = collect_into(kind.as_deref().or(inferred).unwrap_or("Vec"), data, s)?;
            if let Some(out) = shape {
                *out = k;
            }
            return Ok(Some(v));
        }
        let mut total = 0i128;
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for (i, x) in range.enumerate() {
            self.emit(s, Action::LoopIteration)?;
            if i >= self.array_limit() {
                return Err(err(s, "範囲の集計が実行上限を超えました"));
            }
            total += if m.method == "sum" { x } else { 1 };
            if !(MIN_INT..=MAX_INT).contains(&total) {
                return Err(err(s, "合計が整数の範囲を超えました"));
            }
        }
        Ok(Some(Value::Int(total)))
    }

    fn bounded_range(&mut self, it: impl Iterator<Item = i128>, s: Span) -> Result<Vec<i128>> {
        let mut values = Vec::new();
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        for value in it {
            if values.len() >= self.array_limit() {
                return Err(err(s, "配列の上限を超えました"));
            }
            self.emit(s, Action::LoopIteration)?;
            values.push(value);
        }
        Ok(values)
    }

    fn typed_from_iter(
        &mut self,
        kind: &str,
        source: &Expr,
        s: Span,
    ) -> Result<Option<(Value, Shape)>> {
        let form = match kind.strip_prefix("std::collections::").unwrap_or(kind) {
            "HashSet" => Form::Set,
            "VecDeque" => Form::Queue,
            _ => return Ok(None),
        };
        let mut cur = source;
        while let Expr::MethodCall(m) = cur {
            if !matches!(
                m.method.to_string().as_str(),
                "iter" | "into_iter" | "cloned" | "copied"
            ) || !m.args.is_empty()
            {
                return Ok(None);
            }
            cur = &m.receiver;
        }
        let Ok(n) = ident(cur) else { return Ok(None) };
        let mut items = vec![];
        match &self.variable(&n, s)?.shape {
            Shape::Chars | Shape::RefCharItems => {
                for i in self.iteration(source, true)?.indices {
                    items.push(eval::character(self.iter_read(&n, i, s)?, s)?);
                }
            }
            Shape::Segments(RowKind::Text, offsets) => {
                for i in 0..offsets.len() - 1 {
                    items.push(self.read_segment(&n, i, s)?);
                }
            }
            Shape::Tuples | Shape::Pairs => {
                for i in self.iteration(source, true)?.indices {
                    items.push(composite::group(
                        Form::Tuple,
                        self.tuple_row(&n, i, s)?
                            .into_iter()
                            .map(Value::Int)
                            .collect(),
                    ));
                }
            }
            _ => return Ok(None),
        }
        if form == Form::Set {
            let mut seen = std::collections::HashSet::new();
            items.retain(|v| {
                seen.insert(match v {
                    Value::Character(c) => c.to_string(),
                    Value::Text(s) => s.clone(),
                    Value::Composite(c) => c.display(),
                    _ => unreachable!(),
                })
            });
        }
        Ok(Some((composite::group(form, items), Shape::Composite)))
    }
    pub(super) fn builtin_call(
        &mut self,
        path: &str,
        c: &syn::ExprCall,
    ) -> Result<Option<(Value, Shape)>> {
        let s = c.span();
        match path {
            "Vec::with_capacity" if c.args.len() == 1 => {
                let _capacity = self.index(&c.args[0])?;
                return Ok(Some((Value::Array(vec![]), Shape::Plain)));
            }
            "min" | "std::cmp::min" | "cmp::min" | "max" | "std::cmp::max" | "cmp::max"
                if c.args.len() == 2 =>
            {
                let a = self.integer(&c.args[0])?;
                let b = self.integer(&c.args[1])?;
                return Ok(Some((
                    Value::Int(if path.ends_with("min") {
                        a.min(b)
                    } else {
                        a.max(b)
                    }),
                    Shape::Plain,
                )));
            }
            _ => (),
        }
        let Some(kind) = path.strip_suffix("::from_iter") else {
            return Ok(None);
        };
        if c.args.len() != 1 {
            return Err(err(s, "from_iter には引数を1つ指定してください"));
        }
        let source = &c.args[0];
        if let Some(v) = self.typed_from_iter(kind, source, s)? {
            return Ok(Some(v));
        }
        let data = if let Some(range) = self.integer_range(source)? {
            self.bounded_range(range, s)?
        } else if matches!(source, Expr::Array(_) | Expr::Macro(_) | Expr::Repeat(_)) {
            let (Value::Array(data), Shape::Plain) = self.eval_shaped(source)? else {
                return Err(err(s, "整数列が必要です"));
            };
            data
        } else {
            let it = self.iterator(source)?;
            if it.indexed {
                return Err(err(s, "整数列が必要です"));
            }
            it.indices
                .into_iter()
                .map(|i| self.iter_read(&it.name, i, s))
                .collect::<Result<Vec<_>>>()?
        };
        collect_into(kind, data, s).map(Some)
    }
}
fn collect_into(name: &str, mut data: Vec<i128>, s: Span) -> Result<(Value, Shape)> {
    let shape = match name.strip_prefix("std::collections::").unwrap_or(name) {
        "Vec" => Shape::Plain,
        "VecDeque" => Shape::Deque,
        "HashSet" => {
            let mut seen = std::collections::HashSet::new();
            data.retain(|v| seen.insert(*v));
            Shape::Set
        }
        "BTreeSet" => {
            data.sort_unstable();
            data.dedup();
            Shape::OrderedSet(1)
        }
        _ => return Err(err(s, "未対応の収集先です")),
    };
    Ok((Value::Array(data), shape))
}
