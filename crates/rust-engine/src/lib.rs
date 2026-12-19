//! Bounded evaluator. Only main is an entry point; no code generation.
mod change;
mod closures;
pub use change::{Change, Replacement};
mod calls;
mod containers;
mod deque;
mod input;
mod iter_pairs;
mod row_ops;
mod segments;
use segments::RowKind;
mod associated;
mod recursive;
mod stdio;
mod syntax_cases;
mod syntax_ext;
mod vector_record;
use containers::Shape;
mod algorithms;
mod characters;
mod collection;
mod composite;
mod composite_ops;
use algovision_trace::{Composite, Form};
mod eval;
mod extended;
mod extra;
mod flow;
mod inference;
mod ordered;
mod priority;
mod sequence;
mod vec_ops;
use algovision_trace::{Flow, Inputs, Origin};
mod branches;
mod wasi;
pub use wasi::{check_comparison, comparison_uses_proconio};
mod profile;
pub use profile::{run_profile, Config, Report, LARGE_INPUT};
mod statement;
#[derive(PartialEq)]
enum Control {
    Break,
    Continue,
}
use algovision_trace::{Action, Diagnostic, Event, Location, Value};
use proc_macro2::Span;
use std::{collections::HashMap, time::Instant};
use syn::{spanned::Spanned, Expr, Pat};

pub const MAX_STDIN: usize = 32768;
pub const MAX_SOURCE: usize = 32768;
const MAX_ARRAY: usize = 8192;
const MAX_EVENTS: usize = 60000;
const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_INT: i128 = u64::MAX as i128;
const MIN_INT: i128 = i64::MIN as i128;
mod adapters;
mod btree;
mod builtins;
mod contest_libs;
mod mutable_items;
mod numeric;
mod scalars;
type Result<T> = std::result::Result<T, Diagnostic>;
fn location(s: Span) -> Location {
    Location {
        line: s.start().line,
        column: s.start().column + 1,
    }
}
fn err(s: Span, m: impl Into<String>) -> Diagnostic {
    Diagnostic {
        at: location(s),
        message: m.into(),
    }
}
fn syntax(e: syn::Error) -> Diagnostic {
    err(e.span(), format!("構文エラー: {e}"))
}
// Parentheses and clone() preserve the source variable's collection shape.
fn clone_source(mut e: &Expr) -> &Expr {
    loop {
        match e {
            Expr::Paren(p) => e = &p.expr,
            Expr::MethodCall(m) if m.method == "clone" && m.args.is_empty() => e = &m.receiver,
            _ => return e,
        }
    }
}
fn ident(e: &Expr) -> Result<String> {
    if let Expr::Path(p) = e {
        if let Some(i) = p.path.get_ident() {
            return Ok(i.to_string());
        }
    }
    Err(err(e.span(), "未対応: 変数名を指定してください"))
}
fn binding(p: &Pat) -> Result<(String, bool)> {
    match p {
        Pat::Ident(i) if i.by_ref.is_none() && i.subpat.is_none() => {
            Ok((i.ident.to_string(), i.mutability.is_some()))
        }
        Pat::Type(t) => binding(&t.pat),
        _ => Err(err(p.span(), "未対応の変数パターンです")),
    }
}

fn trace_char_option(code: Option<i128>) -> Value {
    Value::CharOptional(
        code.and_then(|x| u32::try_from(x).ok())
            .and_then(char::from_u32),
    )
}
#[derive(Clone)]
struct Variable {
    shape: Shape,
    value: Value,
    mutable: bool,
    fixed: bool,
}
#[derive(Default)]
struct Frame {
    constant_scopes: HashMap<String, std::ops::Range<usize>>,
    fixed_rows: std::collections::HashSet<String>,
    tuple_types: HashMap<String, Vec<Option<scalars::IntType>>>,
    integer_types: HashMap<String, scalars::IntType>,
    windows: HashMap<String, sequence::Windows>,
    id: usize,
    moved: std::collections::HashSet<String>,
    reference_params: std::collections::HashSet<String>,
    // A mutable binding can change which shared slice it points to, never its contents.
    shared_slices: std::collections::HashSet<String>,
    binding_positions: HashMap<String, usize>,
    closures: HashMap<String, std::rc::Rc<closures::LocalClosure>>,
    entries: HashMap<String, (String, i128, usize)>,
    loans: HashMap<String, Vec<bool>>,
    error_types: HashMap<String, scalars::IntType>,
    return_error: Option<scalars::IntType>,
    expected_error: Option<scalars::IntType>,
    map_return: Option<Span>,
    return_type: Option<scalars::IntType>,
    return_tuple: Option<Vec<Option<scalars::IntType>>>,
    branch_types: HashMap<std::ops::Range<usize>, scalars::IntType>,
    versions: HashMap<String, flow::Writers>,
    // A hidden &mut parameter still owns the value to copy back on return.
    hidden_refs: HashMap<String, (Value, Shape, Option<Origin>)>,
    vars: HashMap<String, Variable>,
}
struct Machine<'a> {
    constants: HashMap<String, Value>,
    constant_types: HashMap<String, scalars::IntType>,
    imports: contest_libs::Imports,
    change: Option<Change>,
    profile: Option<profile::Recorder>,
    stdin: input::Cursor,
    pending: Inputs,
    guard: Option<usize>,
    // Resolve map writes through the borrow owner even when a local shadows it.
    entry_owner: Option<usize>,
    links: HashMap<String, Vec<usize>>,
    records: HashMap<String, Vec<String>>,
    record_types: HashMap<String, Vec<Option<scalars::IntType>>>,
    functions: HashMap<String, &'a syn::ItemFn>,
    local_functions: calls::LocalFunctions<'a>,
    call_blocks: HashMap<usize, &'a syn::Block>,
    calls: Vec<usize>,
    base: usize,
    control: Option<Control>,
    returning: Option<(Span, Option<(Value, Shape)>)>,
    events: Vec<Event>,
    frames: Vec<Frame>,
    sequence: usize,
    budget: usize,
    start: Instant,
}
impl Machine<'_> {
    fn array_limit(&self) -> usize {
        if self.profile.is_some() {
            400_000
        } else {
            MAX_ARRAY
        }
    }
    // Only dense repetitions in light mode can exceed the collection limit.
    fn repeat_limit(&self) -> usize {
        if self.profile.as_ref().is_some_and(profile::Recorder::light) {
            2_500_000
        } else {
            self.array_limit()
        }
    }
    fn array_label(&self) -> &'static str {
        if self.profile.is_some() {
            "400,000"
        } else {
            "8,192"
        }
    }
    fn emit(&mut self, s: Span, a: Action) -> Result<()> {
        self.emit_with_address(s, a, None)
    }
    fn emit_with_address(&mut self, s: Span, a: Action, address: Option<Inputs>) -> Result<()> {
        self.emit_event(s, a, address, false)
    }
    fn emit_event(
        &mut self,
        s: Span,
        mut a: Action,
        address: Option<Inputs>,
        inline: bool,
    ) -> Result<()> {
        if self.profile.is_none()
            && (self.events.len() >= MAX_EVENTS || self.start.elapsed().as_secs() >= 2)
        {
            return Err(err(
                s,
                "実行上限（60,000 ステップまたは 2 秒）に達しました。ループ条件を確認してください",
            ));
        }
        // Keep integer-backed options in the interpreter and expose their actual
        // Rust payload in the trace. None needs a layout tag as well.
        let mut option_layout = None;
        if let Action::VariableDeclared { name, value } | Action::VariableChanged { name, value } =
            &mut a
        {
            if let Value::Optional(code) = value {
                let kind = &self.variable(name, s)?.shape;
                if kind.char_option() {
                    *value = trace_char_option(*code);
                    option_layout = Some(if kind.borrowed_option() {
                        "refCharOption"
                    } else {
                        "charOption"
                    });
                }
            }
        }
        let declared_len = if self.profile.is_some() {
            if let Action::ArrayCreated { name, .. } = &a {
                match &self.variable(name, s)?.value {
                    Value::Array(v) | Value::Matrix { data: v, .. } => Some(v.len()),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };
        let cost = match &a {
            Action::ArrayCreated { .. } if declared_len.is_some() => {
                declared_len.unwrap_or_default() * 16
            }
            Action::VariableDeclared {
                value: v @ Value::Composite(_),
                ..
            }
            | Action::VariableChanged {
                value: v @ Value::Composite(_),
                ..
            } => calls::cost(v),
            Action::VariableDeclared {
                value: value @ Value::Text(_),
                ..
            }
            | Action::VariableChanged {
                value: value @ Value::Text(_),
                ..
            } => calls::cost(value),
            Action::Comparison { lhs, rhs, .. }
                if matches!(lhs, Value::Text(_) | Value::Composite(_))
                    || matches!(rhs, Value::Text(_) | Value::Composite(_)) =>
            {
                calls::cost(lhs) + calls::cost(rhs)
            }
            Action::ArrayCreated {
                value: Value::Array(v),
                ..
            }
            | Action::VariableChanged {
                value: Value::Array(v),
                ..
            } => v.len() * 16,
            Action::VariableChanged {
                value: Value::Matrix { data, .. },
                ..
            }
            | Action::ArrayCreated {
                value: Value::Matrix { data, .. },
                ..
            } => data.len() * 16,
            Action::FunctionEntered { args, .. } => args.iter().map(|(_, v)| calls::cost(v)).sum(),
            Action::FunctionReturned {
                result: Some(v), ..
            } => calls::cost(v),
            Action::Output { text } => text.len(),
            _ => 0,
        };
        let char_cell = match &a {
            Action::ArrayWrite { name, .. } | Action::ArrayRead { name, .. }
                if self.profile.is_none() || matches!(a, Action::ArrayWrite { .. }) =>
            {
                self.variable(name, s).is_ok_and(|v| {
                    matches!(
                        v.shape,
                        Shape::Chars | Shape::RefCharItems | Shape::Segments(RowKind::Chars, _)
                    )
                })
            }
            _ => false,
        };
        if let Some(recorder) = self.profile.as_mut() {
            self.stdin.take_span();
            self.pending = Inputs::default();
            self.budget = self
                .budget
                .checked_sub(cost)
                .ok_or_else(|| err(s, "累積データ量の上限に達しました"))?;
            recorder.record(s, &a, char_cell, inline, declared_len)?;
            let end = self.frames.len() - usize::from(matches!(a, Action::FunctionReturned { .. }));
            recorder.checkpoint(&self.frames[..end]);
            if recorder.stopped() {
                // Stop at the event boundary, before enclosing scopes unwind.
                recorder.capture(&self.frames[..end]);
                return Err(err(s, "指定ステップに到達しました"));
            }
            return Ok(());
        }
        let step = self.events.len() + 1;
        let mut flow = self.provenance(&a, step);
        if let (Some(flow), Some(address)) = (&mut flow, address) {
            flow.data.indices = address.inputs;
            flow.data.partial |= address.partial;
        }
        let row_offsets = if let Action::VariableChanged {
            name,
            value: Value::Array(_),
        } = &a
        {
            match &self.variable(name, s)?.shape {
                Shape::Segments(_, offsets) => Some(offsets.clone()),
                _ => None,
            }
        } else {
            None
        };
        let cost = cost
            + flow.as_ref().map_or(0, |f| flow::input_cost(&f.data))
            + row_offsets.as_ref().map_or(0, |v| v.len() * 8);
        self.budget = self
            .budget
            .checked_sub(cost)
            .ok_or_else(|| err(s, "メモリ使用量の上限に達しました"))?;
        self.events.push(Event {
            layout: match &a {
                _ if option_layout.is_some() => option_layout.map(String::from),
                _ if inline => Some("inline".into()),
                Action::ArrayRead { name, .. } | Action::ArrayWrite { name, .. }
                    if self.row_kind(name, s)? == Shape::Bools =>
                {
                    Some("bool".into())
                }
                _ if char_cell => Some("chars".into()),
                Action::VariableChanged { name, .. } => match self.variable(name, s)?.shape {
                    Shape::Bools | Shape::Cube(_, _, true)
                        if matches!(
                            &a,
                            Action::VariableChanged {
                                value: Value::Array(_),
                                ..
                            }
                        ) =>
                    {
                        Some("bool".into())
                    }
                    Shape::Chars | Shape::RefCharItems
                        if matches!(
                            &a,
                            Action::VariableChanged {
                                value: Value::Array(_),
                                ..
                            }
                        ) =>
                    {
                        Some("chars".into())
                    }
                    Shape::OrderedSet(2) => Some("setPairs".into()),
                    Shape::OrderedSet(3) => Some("setTriples".into()),
                    Shape::OrderedSet(4) => Some("setQuads".into()),
                    ref kind if kind.tuple_width().is_some() => {
                        kind.sequence_tag().map(String::from)
                    }
                    Shape::MinPairs => Some("minPairs".into()),
                    Shape::FirstReverse => Some("firstReversePairs".into()),
                    Shape::MinChars | Shape::MinRefChars => Some("minCharPairs".into()),
                    Shape::Segments(RowKind::Weighted, _) => Some("weighted".into()),
                    Shape::Segments(RowKind::Bools, _) => Some("boolRows".into()),
                    Shape::Segments(RowKind::Chars, _) => Some("charRows".into()),
                    _ => None,
                },
                _ => None,
            },
            row_offsets,
            input_span: self.stdin.take_span(),
            step,
            flow,
            at: location(s),
            scope: self
                .entry_owner
                .unwrap_or_else(|| self.frames.last().map_or(0, |f| f.id)),
            action: a,
        });
        if self.change.as_ref().is_some_and(|c| c.step == step) {
            self.apply_change(s)?;
        }
        Ok(())
    }
    fn variable(&self, n: &str, s: Span) -> Result<&Variable> {
        let frame = self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| self.entry_owner.is_none_or(|owner| f.id == owner) && f.vars.contains_key(n))
            .ok_or_else(|| err(s, format!("変数 {n} が見つかりません")))?;
        if frame.moved.contains(n) {
            return Err(err(
                s,
                format!("{n} は移動済みです。複製には clone() を使います"),
            ));
        }
        if frame.loans.get(n).is_some_and(|v| v.contains(&true)) {
            return Err(err(s, format!("{n} は可変借用中です")));
        }
        frame
            .vars
            .get(n)
            .ok_or_else(|| err(s, format!("変数 {n} が見つかりません")))
    }
    fn writable(&mut self, n: &str, s: Span) -> Result<&mut Variable> {
        if self.is_shared_slice(n) {
            return Err(err(s, "共有スライスの内容は変更できません"));
        }
        self.writable_binding(n, s)
    }
    fn is_shared_slice(&self, n: &str) -> bool {
        self.frames[self.base..]
            .iter()
            .rev()
            .find(|f| f.vars.contains_key(n))
            .is_some_and(|f| f.shared_slices.contains(n))
    }
    fn writable_binding(&mut self, n: &str, s: Span) -> Result<&mut Variable> {
        self.variable(n, s)?;
        let frame = self.frames[self.base..]
            .iter_mut()
            .rev()
            .find(|f| f.vars.contains_key(n))
            .unwrap();
        if frame.loans.get(n).is_some_and(|v| !v.is_empty()) {
            return Err(err(s, format!("{n} は借用中です")));
        }
        let v = frame
            .vars
            .get_mut(n)
            .ok_or_else(|| err(s, format!("変数 {n} が見つかりません")))?;
        if !v.mutable {
            return Err(err(s, format!("{n} を変更するには let mut が必要です")));
        }
        Ok(v)
    }
    fn array(&self, n: &str, s: Span) -> Result<&Vec<i128>> {
        match &self.variable(n, s)?.value {
            Value::Array(a) => Ok(a),
            _ => Err(err(s, "整数配列が必要です")),
        }
    }
    fn bind_local(&mut self, n: String, v: Variable, s: Span) -> Result<()> {
        self.clear_binding(&n, s)?;
        self.declare(n, v, s)
    }
    fn clear_binding(&mut self, name: &str, s: Span) -> Result<()> {
        let n = name.to_owned();
        // The initializer and its input origins have already been evaluated.
        // Only replace the current block's binding, never an enclosing one.
        if let Some(frame) = self.frames.last_mut() {
            if frame.loans.get(&n).is_some_and(|loans| !loans.is_empty()) {
                return Err(err(s, format!("{n} は借用中です")));
            }
            frame.closures.remove(&n);
            frame.entries.remove(&n);
            frame.preserve_windows(&n);
            frame.windows.remove(&n);
            if let Some(old) = frame.vars.remove(&n) {
                if frame.reference_params.remove(&n) && old.mutable {
                    let last = frame.versions.get(&n).map(|writer| writer.last);
                    frame
                        .hidden_refs
                        .entry(n.clone())
                        .or_insert((old.value, old.shape, last));
                }
                frame.tuple_types.remove(&n);
                frame.integer_types.remove(&n);
                frame.error_types.remove(&n);
                frame.shared_slices.remove(&n);
                frame.fixed_rows.remove(&n);
                frame.moved.remove(&n);
                frame.loans.remove(&n);
            }
        }
        Ok(())
    }
    fn declare(&mut self, n: String, v: Variable, s: Span) -> Result<()> {
        if n.len() > 80 {
            return Err(err(s, "変数名は80バイト以内にしてください"));
        }
        let action = match &v.value {
            Value::Array(_) | Value::Matrix { .. } => Action::ArrayCreated {
                name: n.clone(),
                // The recorder reads the length from the live binding. Only detailed traces retain the payload.
                value: if self.profile.is_some() {
                    Value::Array(Vec::new())
                } else {
                    v.value.clone()
                },
                fixed: v.fixed,
                hint: v.shape.hint(&self.records, &v.value),
            },
            _ => Action::VariableDeclared {
                name: n.clone(),
                value: v.value.clone(),
            },
        };
        let f = self
            .frames
            .last_mut()
            .ok_or_else(|| err(s, "スコープがありません"))?;
        if f.vars.contains_key(&n) {
            return Err(err(s, "未対応: 同じスコープでの変数の再宣言"));
        }
        f.binding_positions.insert(n.clone(), s.byte_range().start);
        f.vars.insert(n, v);
        self.emit(s, action)
    }
}

// Bound nested groups before recursive AST parsing, including macro input.
fn check_depth(stream: proc_macro2::TokenStream, depth: usize) -> Result<()> {
    for token in stream {
        if let proc_macro2::TokenTree::Group(g) = token {
            if depth >= 32 {
                return Err(err(g.span(), "構文の入れ子は 32 段までです"));
            }
            check_depth(g.stream(), depth + 1)?;
        }
    }
    Ok(())
}

pub fn execute(src: &str) -> Result<Vec<Event>> {
    execute_recorded(src).map_err(|failure| failure.error)
}
pub fn execute_recorded(src: &str) -> std::result::Result<Vec<Event>, algovision_trace::Failure> {
    execute_with_input(src, "")
}
pub fn execute_with_input(
    src: &str,
    stdin: &str,
) -> std::result::Result<Vec<Event>, algovision_trace::Failure> {
    execute_with_change(src, stdin, None)
}
pub fn execute_with_change(
    src: &str,
    stdin: &str,
    change: Option<Change>,
) -> std::result::Result<Vec<Event>, algovision_trace::Failure> {
    let mut history = Vec::new();
    let result = execute_inner(src, stdin, &mut history, &mut None, change);
    result.map_err(|error| algovision_trace::Failure { error, history })
}
fn execute_inner(
    src: &str,
    stdin: &str,
    partial: &mut Vec<Event>,
    profile: &mut Option<profile::Recorder>,
    change: Option<Change>,
) -> Result<Vec<Event>> {
    if stdin.len() > MAX_STDIN && profile.is_none() {
        return Err(err(
            Span::call_site(),
            "標準入力は 32 KiB 以内にしてください",
        ));
    }
    if src.len() > MAX_SOURCE {
        return Err(err(Span::call_site(), "ソースは 32 KiB 以内にしてください"));
    }
    // The interpreter has nested Rust calls of its own. Keep stack space independent
    // of the platform's default thread size, including debug builds.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn_scoped(scope, || run(src, stdin, partial, profile, change))
            .map_err(|_| err(Span::call_site(), "評価スレッドを開始できません"))?
            .join()
            .map_err(|_| err(Span::call_site(), "評価中にエラーが発生しました"))?
    })
}
fn run(
    src: &str,
    stdin: &str,
    partial: &mut Vec<Event>,
    profile: &mut Option<profile::Recorder>,
    change: Option<Change>,
) -> Result<Vec<Event>> {
    if let Ok(stream) = src.parse::<proc_macro2::TokenStream>() {
        check_depth(stream, 0)?;
    }
    let mut file = syn::parse_file(src).map_err(syntax)?;
    associated::lower(&mut file)?;
    let labels = vector_record::lower(&mut file)?;
    let containers::RecordDefinitions {
        names: records,
        types: record_types,
    } = containers::definitions(&file)?;
    syntax_ext::lower(&mut file, &records)?;
    let functions = calls::definitions(&file)?;
    let arguments = syntax_ext::macro_blocks(&file);
    let main = *functions
        .get("main")
        .ok_or_else(|| err(file.span(), "fn main() が必要です"))?;
    if let Some(p) = profile {
        p.field_labels = labels.clone();
        p.locate(&file)?;
    }
    let mut vm = Machine {
        constants: HashMap::new(),
        constant_types: HashMap::new(),
        imports: contest_libs::Imports::read(&file),
        change,
        entry_owner: None,
        budget: if profile.is_some() {
            64 * 1024 * 1024
        } else {
            MAX_BYTES
        },
        profile: profile.take(),
        stdin: input::Cursor::new(stdin, false),
        pending: Inputs::default(),
        guard: None,
        links: recursive::definitions(&file),
        records,
        record_types,
        functions,
        local_functions: calls::LocalFunctions::collect(&file, &arguments)?,
        call_blocks: HashMap::from([(0, &*main.block)]),
        calls: vec![],
        base: 0,
        returning: None,
        control: None,
        events: vec![],
        frames: vec![Frame::default()],
        sequence: 0,
        start: Instant::now(),
    };
    let result = (|| {
        vm.load_constants(&file)?;
        vm.block(&main.block, false)?;
        vm.check_control(main.span())?;
        if vm.change.is_some() {
            return Err(err(main.span(), "指定した変更位置に到達しませんでした"));
        }
        if let Some((at, Some(_))) = vm.returning {
            return Err(err(at, "main から値を返すことはできません"));
        }
        vm.emit(
            main.block.brace_token.span.close(),
            Action::ExecutionFinished,
        )?;
        Ok(())
    })();
    if vm.profile.as_ref().is_some_and(profile::Recorder::stopped) {
        *profile = vm.profile.take();
        return Ok(vec![]);
    }
    if let Err(error) = result {
        vector_record::label_trace(&mut vm.events, &labels);
        *partial = vm.events;
        return Err(error);
    }
    if let Some(mut p) = vm.profile.take() {
        p.capture(&vm.frames);
        *profile = Some(p);
    } else {
        inference::annotate(&vm.call_blocks, &mut vm.events);
        vector_record::label_trace(&mut vm.events, &labels);
    }
    Ok(vm.events)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_bound() {
        assert!(execute(&" ".repeat(MAX_SOURCE + 1)).is_err())
    }
    #[test]
    fn checked_math() {
        for expr in ["1 / 0", "18446744073709551615 + 1", "true + 1", "-1 % 0"] {
            assert!(execute(&format!("fn main(){{let a={expr};}}")).is_err())
        }
    }
}
