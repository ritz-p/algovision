//! Standard input operations for the bounded evaluator. Match syntax trees,
//! then consume only the text supplied with the current execution.
use super::*;
use crate::input::{path, scalar, Cursor};
use syn::{ExprMethodCall as Method, GenericArgument, PathArguments, Type};

fn method(e: &Expr) -> Option<&Method> {
    if let Expr::MethodCall(m) = e {
        Some(m)
    } else {
        None
    }
}
fn unwrap(m: &Method) -> bool {
    (m.method == "unwrap" && m.args.is_empty())
        || (m.method == "expect"
            && m.args.len() == 1
            && matches!(&m.args[0],Expr::Lit(l) if matches!(l.lit,syn::Lit::Str(_))))
}
fn type_name(t: &Type) -> Option<String> {
    if let Type::Path(p) = t {
        let segment = p.path.segments.last()?;
        if segment.ident == "Vec" {
            if let PathArguments::AngleBracketed(args) = &segment.arguments {
                if let Some(GenericArgument::Type(t)) = args.args.first() {
                    return type_name(t);
                }
            }
        }
        Some(path(&p.path))
    } else {
        None
    }
}
fn generic(m: &Method) -> Option<String> {
    let GenericArgument::Type(t) = m.turbofish.as_ref()?.args.first()? else {
        return None;
    };
    type_name(t)
}
fn map_parse(m: &Method) -> Option<String> {
    if m.method != "map" || m.args.len() != 1 {
        return None;
    }
    let Expr::Closure(c) = &m.args[0] else {
        return None;
    };
    if c.inputs.len() != 1 {
        return None;
    }
    let Pat::Ident(var) = &c.inputs[0] else {
        return None;
    };
    let un = method(&c.body)?;
    if !unwrap(un) {
        return None;
    }
    let parse = method(&un.receiver)?;
    if parse.method != "parse"
        || !parse.args.is_empty()
        || !matches!(&*parse.receiver,Expr::Path(p) if p.path.is_ident(&var.ident))
    {
        return None;
    }
    Some(generic(parse).unwrap_or_default())
}
fn split(m: &Method) -> bool {
    m.args.is_empty() && (m.method == "split_whitespace" || m.method == "split_ascii_whitespace")
}
impl Machine<'_> {
    fn reader(&self, e: &Expr) -> bool {
        if let Expr::Call(c) = e {
            let Expr::Path(p) = &*c.func else {
                return false;
            };
            return c.args.is_empty()
                && match path(&p.path).as_str() {
                    "stdin" => !self.functions.contains_key("stdin"),
                    "io::stdin" | "std::io::stdin" => true,
                    _ => false,
                };
        }
        if let Some(m) = method(e) {
            return m.method == "lock" && m.args.is_empty() && self.reader(&m.receiver);
        }
        matches!(e,Expr::Path(p) if p.path.get_ident().is_some_and(|n| self.variable(&n.to_string(),e.span()).is_ok_and(|v|v.shape==Shape::Reader)))
    }
    pub(super) fn text_value(&mut self, e: &Expr) -> Result<String> {
        if let Value::Text(text) = self.eval(e)? {
            Ok(text)
        } else {
            Err(err(e.span(), "標準入力の文字列が必要です"))
        }
    }
    fn split_cursor(&mut self, m: &Method) -> Result<Cursor> {
        let text = self.text_value(&m.receiver)?;
        let mut source = &*m.receiver;
        let mut trim = false;
        while let Expr::MethodCall(call) = source {
            if call.method == "trim" {
                trim = true
            } else if !unwrap(call) {
                break;
            }
            source = &call.receiver;
        }
        let base = ident(source).ok().and_then(|name| {
            let var = self.variable(&name, source.span()).ok()?;
            let Value::Text(original) = &var.value else {
                return None;
            };
            let writer = self.frames[self.base..]
                .iter()
                .rev()
                .find_map(|f| f.versions.get(&name))?;
            let event = self.events.get(writer.last.step.checked_sub(1)?)?;
            // lines().unwrap() and a direct copy can introduce one extra binding.
            let [_, end] = event.input_span.or_else(|| {
                let [origin] = event.flow.as_ref()?.data.inputs.as_slice() else {
                    return None;
                };
                self.events.get(origin.step.checked_sub(1)?)?.input_span
            })?;
            let start = self.stdin.start_of(original, end)?;
            if trim {
                (original.trim() == text)
                    .then_some(start + original.len() - original.trim_start().len())
            } else {
                (original == &text).then_some(start)
            }
        });
        Ok(Cursor::split(
            &text,
            m.method == "split_ascii_whitespace",
            base,
        ))
    }
    pub(super) fn is_lines(&self, e: &Expr) -> bool {
        match e {
            Expr::MethodCall(m) => {
                m.method == "lines" && m.args.is_empty() && self.reader(&m.receiver)
            }
            Expr::Path(_) => ident(e).is_ok_and(|n| {
                self.variable(&n, e.span())
                    .is_ok_and(|v| v.shape == Shape::Lines)
            }),
            _ => false,
        }
    }
    fn line_value(&mut self) -> Option<String> {
        let mut line = self.stdin.read(true);
        if line.is_empty() {
            return None;
        }
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }
        if let Some([start, end]) = self.stdin.take_span() {
            self.stdin.include(Some([
                start,
                if line.is_empty() {
                    end
                } else {
                    start + line.len()
                },
            ]));
        }
        Some(line)
    }
    fn is_line_result(&self, e: &Expr) -> bool {
        ident(e).is_ok_and(|name| {
            self.variable(&name, e.span())
                .is_ok_and(|v| v.shape == Shape::LineResult)
        })
    }
    fn next_line(&mut self, m: &Method) -> Result<Option<Value>> {
        if !unwrap(m) {
            return Ok(None);
        }
        let Some(next) = method(&m.receiver) else {
            return Ok(None);
        };
        if next.method != "next" || !next.args.is_empty() || !self.is_lines(&next.receiver) {
            return Ok(None);
        }
        if let Expr::Path(_) = &*next.receiver {
            self.writable(&ident(&next.receiver)?, m.span())?;
        }
        self.line_value()
            .map(|v| Some(Value::Text(v)))
            .ok_or_else(|| err(m.span(), "標準入力に次の行がありません"))
    }
    pub(super) fn lines_loop(
        &mut self,
        pat: &Pat,
        body: &syn::Block,
        s: Span,
        unwrapped: bool,
    ) -> Result<()> {
        self.emit(s, Action::LoopStarted { depth: 1 })?;
        while let Some(text) = self.line_value() {
            self.pending = Inputs::default();
            let span = self.stdin.take_span();
            self.emit(s, Action::LoopIteration)?;
            self.stdin.include(span);
            self.push_binding(pat, Value::Text(text))?;
            if !unwrapped {
                let (name, _) = binding(pat)?;
                if let Some(v) = self.frames.last_mut().and_then(|f| f.vars.get_mut(&name)) {
                    v.shape = Shape::LineResult;
                }
            }
            self.block(body, false)?;
            self.leave_binding(body.brace_token.span.close())?;
            if self.end_iteration() {
                break;
            }
        }
        Ok(())
    }
    pub fn io_binding(&mut self, e: &Expr) -> Result<Option<(Value, Shape)>> {
        if !matches!(e, Expr::Path(_)) && self.reader(e) {
            return Ok(Some((Value::Text("stdin".into()), Shape::Reader)));
        }
        if let Expr::Call(c) = e {
            if matches!(&*c.func,Expr::Path(p) if matches!(path(&p.path).as_str(),"std::io::read_to_string"|"io::read_to_string"))
            {
                return Err(err(
                    c.span(),
                    "read_to_string の結果を unwrap() してください",
                ));
            }
        }
        let Some(m) = method(e) else { return Ok(None) };
        if self.is_lines(e) {
            return Ok(Some((Value::Text("lines".into()), Shape::Lines)));
        }
        if let Some(line) = self.next_line(m)? {
            return Ok(Some((line, Shape::LineResult)));
        }
        let mapper = map_parse(m);
        let stage = if mapper.is_some() {
            method(&m.receiver)
        } else {
            Some(m)
        };
        if let Some(stage) = stage.filter(|m| split(m) && self.record_call(m).is_none()) {
            let cursor = self.split_cursor(stage)?;
            return Ok(Some((Value::Int(0), Shape::Words(cursor, mapper))));
        }
        Ok(None)
    }
    pub fn io_statement(&mut self, m: &Method) -> Result<bool> {
        if unwrap(m)
            && method(&m.receiver)
                .is_some_and(|n| n.method == "read_line" || n.method == "read_to_string")
        {
            self.io_value(m, None)?
                .ok_or_else(|| err(m.span(), "stdin() の読み取りを指定してください"))?;
            return Ok(true);
        }
        if m.method == "clear" && m.args.is_empty() {
            let name = ident(&m.receiver)?;
            if matches!(self.variable(&name, m.span())?.value, Value::Text(_)) {
                let value = Value::Text(String::new());
                self.writable(&name, m.span())?.value = value.clone();
                self.emit(m.span(), Action::VariableChanged { name, value })?;
                return Ok(true);
            }
        }
        Ok(false)
    }
    // A common Rust idiom shadows the line buffer with its parsed value.
    pub fn shadows_buffer(&self, e: &Expr, name: &str) -> bool {
        let Some(top) = method(e) else {
            return false;
        };
        if unwrap(top)
            && self.is_line_result(&top.receiver)
            && matches!(&*top.receiver,Expr::Path(p) if p.path.is_ident(name))
        {
            return true;
        }
        if !unwrap(top) && top.method != "collect" && !split(top) {
            return false;
        }
        let mut base = e;
        let mut parsed = false;
        while let Some(m) = method(base) {
            parsed |= m.method == "parse" || split(m);
            base = &m.receiver;
        }
        parsed
            && matches!(base,Expr::Path(p) if p.path.is_ident(name))
            && self
                .frames
                .last()
                .and_then(|f| f.vars.get(name))
                .is_some_and(|v| matches!(v.value, Value::Text(_)) && v.shape == Shape::Plain)
    }
    pub fn io_local(&mut self, e: &Expr, p: &Pat) -> Result<Option<Value>> {
        let Some(m) = method(e) else { return Ok(None) };
        let Pat::Type(t) = p else { return Ok(None) };
        self.io_value(m, type_name(&t.ty).as_deref())
    }
    fn next_word(&mut self, name: &str, s: Span, hint: Option<&str>) -> Result<Option<Value>> {
        let v = self.writable(name, s)?;
        let (Shape::Words(cursor, mapper), Value::Int(count)) = (&mut v.shape, &mut v.value) else {
            return Err(err(s, "split_whitespace() の変数が必要です"));
        };
        let Some(word) = cursor.word() else {
            return Ok(None);
        };
        let result = match mapper {
            Some(t) => scalar(
                word,
                if t.is_empty() {
                    hint.unwrap_or("i64")
                } else {
                    t
                },
                s,
            )?,
            None => Value::Text(word.to_owned()),
        };
        let span = cursor.take_span();
        *count += 1;
        let value = Value::Int(*count);
        self.stdin.include(span);
        let outer = std::mem::take(&mut self.pending);
        self.note(name, None);
        self.emit(
            s,
            Action::VariableChanged {
                name: name.to_owned(),
                value,
            },
        )?;
        self.pending = outer;
        self.note(name, None);
        Ok(Some(result))
    }
    fn collect_input(&mut self, m: &Method, hint: Option<&str>) -> Result<Option<Value>> {
        let s = m.span();
        let collected = generic(m);
        let element_ty = collected.as_deref().or(hint);
        if let Some(stage) =
            method(&m.receiver).filter(|stage| stage.method == "map" && stage.args.len() == 1)
        {
            let range = match &*stage.receiver {
                Expr::Paren(p) => &*p.expr,
                e => e,
            };
            if let Expr::Range(r) = range {
                let Expr::Closure(c) = &stage.args[0] else {
                    return Err(err(s, "map のクロージャが必要です"));
                };
                if c.inputs.len() != 1 || !matches!(c.inputs[0], Pat::Wild(_)) {
                    return Err(err(s, "範囲からの読み込みには |_| を使ってください"));
                }
                let start = self.integer(
                    r.start
                        .as_deref()
                        .ok_or_else(|| err(s, "範囲の開始が必要です"))?,
                )?;
                let end = self.integer(
                    r.end
                        .as_deref()
                        .ok_or_else(|| err(s, "範囲の終了が必要です"))?,
                )? + i64::from(matches!(r.limits, syn::RangeLimits::Closed(_)));
                if end - start > self.array_limit() as i64 {
                    return Err(err(
                        s,
                        format!("配列は {} 要素までです", self.array_limit()),
                    ));
                }
                let mut outer = std::mem::take(&mut self.pending);
                let mut a = vec![];
                let mut cells = vec![];
                for _ in start..end {
                    let value = self.eval_with_hint(&c.body, element_ty)?;
                    a.push(eval::int(value, c.body.span())?);
                    let deps = std::mem::take(&mut self.pending);
                    outer.partial |= deps.partial;
                    cells.push(deps.inputs);
                }
                self.pending = outer;
                // Each next_word links to its predecessor. The latest read covers the
                // whole iterator chain, while each cell keeps its own exact origins.
                for &origin in cells.iter().flatten() {
                    let Some(event) = self.events.get(origin.step.wrapping_sub(1)) else {
                        continue;
                    };
                    let source = match &event.action {
                        Action::VariableChanged { name, .. }
                            if self
                                .variable(name, s)
                                .is_ok_and(|v| matches!(v.shape, Shape::Words(..))) =>
                        {
                            Some(name.clone())
                        }
                        _ => None,
                    };
                    if let Some(name) = source {
                        self.note(&name, None);
                    } else {
                        self.add_origin(origin);
                    }
                }
                self.pending.cells = cells;
                return Ok(Some(Value::Array(a)));
            }
        }
        let mut source = &*m.receiver;
        let mut limit = None;
        let mut mapper = None;

        for _ in 0..2 {
            let Some(stage) = method(source) else { break };
            if stage.method == "take" && stage.args.len() == 1 && limit.is_none() {
                limit = Some(&stage.args[0]);
                source = &stage.receiver;
            } else if let Some(t) = map_parse(stage) {
                if mapper.is_some() {
                    break;
                }
                mapper = Some(t);
                source = &stage.receiver;
            } else {
                break;
            }
        }
        let mut data = if let Some(raw) = method(source).filter(|n| split(n)) {
            self.split_cursor(raw)?
        } else if let Expr::Path(p) = source {
            let Some(id) = p.path.get_ident() else {
                return Ok(None);
            };
            let name = id.to_string();
            let Shape::Words(cursor, parse) = &self.variable(&name, s)?.shape else {
                return Ok(None);
            };
            if parse.is_some() && mapper.is_some() {
                return Err(err(s, "二重の parse は未対応です"));
            }
            mapper = mapper.or_else(|| parse.clone());
            let data = cursor.clone();
            self.note(&name, None);
            // collect takes ownership, so even an immutable binding can be consumed.
            let frame = self.frames[self.base..]
                .iter_mut()
                .rev()
                .find(|f| f.vars.contains_key(&name))
                .unwrap();
            frame.moved.insert(name.clone());
            self.pending.moved = Some((name, frame.id));
            data
        } else {
            return Ok(None);
        };
        let Some(parsed) = mapper else {
            return Err(err(s, "整数への map と parse を指定してください"));
        };
        let ty = if parsed.is_empty() {
            element_ty.unwrap_or("i64")
        } else {
            &parsed
        };
        let count = limit
            .map(|e| self.index(e))
            .transpose()?
            .unwrap_or(usize::MAX);
        let mut a = vec![];
        while a.len() < count {
            let Some(word) = data.word() else { break };
            if a.len() == self.array_limit() {
                return Err(err(
                    s,
                    format!("配列は {} 要素までです", self.array_limit()),
                ));
            }
            a.push(eval::int(scalar(word, ty, s)?, s)?);
        }
        self.stdin.include(data.take_span());
        Ok(Some(Value::Array(a)))
    }
    pub fn io_value(&mut self, m: &Method, hint: Option<&str>) -> Result<Option<Value>> {
        let s = m.span();
        if m.method == "collect" && m.args.is_empty() {
            return self.collect_input(m, hint);
        }
        if !unwrap(m) {
            return Ok(None);
        }
        if self.is_line_result(&m.receiver) {
            return self.eval(&m.receiver).map(Some);
        }
        if let Expr::Call(c) = &*m.receiver {
            if matches!(&*c.func,Expr::Path(p) if matches!(path(&p.path).as_str(),"std::io::read_to_string"|"io::read_to_string"))
                && c.args.len() == 1
                && self.reader(&c.args[0])
            {
                return Ok(Some(Value::Text(self.stdin.read(false))));
            }
        }
        let Some(inner) = method(&m.receiver) else {
            return Ok(None);
        };
        if let Some(line) = self.next_line(inner)? {
            return Ok(Some(line));
        }
        if inner.method == "read_line" || inner.method == "read_to_string" {
            if !self.reader(&inner.receiver) || inner.args.len() != 1 {
                return Err(err(s, "stdin() と &mut String を指定してください"));
            }
            let Expr::Reference(r) = &inner.args[0] else {
                return Err(err(s, "&mut が必要です"));
            };
            if r.mutability.is_none() {
                return Err(err(s, "&mut が必要です"));
            }
            let name = ident(&r.expr)?;
            let chunk = self.stdin.read(inner.method == "read_line");
            let limit = if self.profile.is_some() {
                LARGE_INPUT
            } else {
                MAX_SOURCE
            };
            self.note(&name, None);
            let v = self.writable(&name, s)?;
            let Value::Text(text) = &mut v.value else {
                return Err(err(s, "String が必要です"));
            };
            if text.len() + chunk.len() > limit {
                return Err(err(s, format!("文字列は {} KiB 以内です", limit / 1024)));
            }
            text.push_str(&chunk);
            let value = v.value.clone();
            self.emit(s, Action::VariableChanged { name, value })?;
            Ok(Some(Value::Int(chunk.len() as i64)))
        } else if inner.method == "parse" && inner.args.is_empty() {
            let explicit = generic(inner);
            let ty = explicit.as_deref().or(hint).unwrap_or("i64");
            let text = self.text_value(&inner.receiver)?;
            Ok(Some(scalar(&text, ty, s)?))
        } else if inner.method == "next" && inner.args.is_empty() {
            if let Some(splitter) = method(&inner.receiver).filter(|n| split(n)) {
                let mut cursor = self.split_cursor(splitter)?;
                let word = cursor
                    .word()
                    .ok_or_else(|| err(s, "標準入力が不足しています"))?
                    .to_owned();
                self.stdin.include(cursor.take_span());
                return Ok(Some(Value::Text(word)));
            }
            let name = ident(&inner.receiver)?;
            Ok(Some(
                self.next_word(&name, s, hint)?
                    .ok_or_else(|| err(s, "標準入力が不足しています"))?,
            ))
        } else {
            Ok(None)
        }
    }
}
