//! Bounded change log. No full Event or provenance graph is retained.
use super::*;
use serde::{Deserialize, Serialize};
use syn::visit::Visit;

pub const LARGE_INPUT: usize = 4 * 1024 * 1024;
#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct Config {
    pub at: usize,
    pub light: bool,
    pub interval: usize,
    pub variable: String,
    pub function: String,
    pub line: usize,
    pub steps: usize,
    pub timeout: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            at: 0,
            light: false,
            interval: 1,
            variable: String::new(),
            function: String::new(),
            line: 0,
            steps: 2_000_000,
            timeout: 5000,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Snapshot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plane_rows: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_offsets: Option<Vec<usize>>,
    pub bools: bool,
    pub name: String,
    pub cols: usize,
    pub chars: bool,
    #[serde(serialize_with = "algovision_trace::integers")]
    pub data: Vec<i128>,
}
// Step, source line, binding name, operation, index, scalar or second swap index.
type Change = (usize, usize, String, &'static str, Option<usize>, String);
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub checkpoints: Vec<Checkpoint>,
    pub lines: HashMap<usize, Load>,
    pub functions: HashMap<String, Load>,
    pub scalars: Vec<(String, String)>,
    pub stopped: bool,
    pub output: String,
    pub steps: usize,
    pub ms: f64,
    pub changes: Vec<Change>,
    pub matched: usize,
    pub arrays: Vec<Snapshot>,
    pub omitted: usize,
    pub peak: Option<usize>,
}
#[derive(Debug, Serialize)]
pub struct Checkpoint {
    pub steps: usize,
    pub arrays: Vec<Snapshot>,
    pub scalars: Vec<(String, String)>,
    pub omitted: usize,
}
impl Checkpoint {
    fn cost(&self) -> usize {
        self.arrays
            .iter()
            .map(|a| a.data.len() + a.row_offsets.as_ref().map_or(0, Vec::len) + a.name.len() + 1)
            .sum::<usize>()
            + self
                .scalars
                .iter()
                .map(|(n, v)| n.len() + v.len() + 1)
                .sum::<usize>()
    }
}
#[derive(Debug, Default, Serialize)]
pub struct Load {
    pub hits: usize,
    pub steps: usize,
}
pub(super) struct Recorder {
    pub(super) field_labels: HashMap<String, String>,
    stride: usize,
    start: Instant,
    config: Config,
    report: Report,
    stack: Vec<String>,
    range: Option<(usize, usize)>,
}
impl<'ast> Visit<'ast> for Recorder {
    fn visit_expr(&mut self, e: &'ast Expr) {
        if matches!(e, Expr::ForLoop(_) | Expr::While(_) | Expr::Loop(_))
            && e.span().start().line == self.config.line
        {
            self.range = Some((e.span().start().line, e.span().end().line));
        } else {
            syn::visit::visit_expr(self, e);
        }
    }
}
impl Recorder {
    pub(super) fn light(&self) -> bool {
        self.config.light
    }
    // Thin the samples as the run grows. Charge both array cells and names
    // against the IPC budget, independently of the filtered change log.
    pub fn checkpoint(&mut self, frames: &[Frame]) {
        let steps = self.report.steps;
        if !self.config.light || self.config.at != 0 || !steps.is_multiple_of(self.stride) {
            return;
        }
        self.capture(frames);
        let r = &mut self.report;
        r.checkpoints.push(Checkpoint {
            steps,
            arrays: std::mem::take(&mut r.arrays),
            scalars: std::mem::take(&mut r.scalars),
            omitted: std::mem::take(&mut r.omitted),
        });
        while r.checkpoints.len() > 64
            || r.checkpoints.iter().map(Checkpoint::cost).sum::<usize>() > 480_000
        {
            self.stride *= 2;
            r.checkpoints
                .retain(|c| c.steps.is_multiple_of(self.stride));
        }
    }
    pub fn locate(&mut self, file: &syn::File) -> Result<()> {
        if self.config.light && self.config.line != 0 {
            self.visit_file(file);
            if self.range.is_none() {
                return Err(err(file.span(), "指定行で始まるループがありません"));
            }
        }
        Ok(())
    }
    pub fn capture(&mut self, frames: &[Frame]) {
        if !self.config.light {
            return;
        }
        let mut remaining = 400_000;
        let mut vars = vec![];
        for frame in frames.iter().rev() {
            for (name, v) in &frame.vars {
                if !frame.moved.contains(name) {
                    vars.push((name, v, frame.id));
                }
            }
        }
        vars.sort_by(|a, b| a.0.cmp(b.0));
        let mut seen = std::collections::HashSet::new();
        for (name, v, id) in vars {
            let name = self.field_labels.get(name).unwrap_or(name);
            let name = if seen.insert(name) {
                name.clone()
            } else {
                format!("{name} (scope {id})")
            };
            let (data, cols) = match &v.value {
                Value::Matrix { data, cols } => (data, cols),
                Value::Array(a) => (a, &0),
                _ => {
                    if self.report.scalars.len() < 128 {
                        let label = match &v.value {
                            Value::Optional(code) if v.shape.char_option() => {
                                scalar(&trace_char_option(*code))
                            }
                            value => scalar(value),
                        };
                        self.report.scalars.push((name, label))
                    }
                    continue;
                }
            };
            let offsets = match &v.shape {
                Shape::Segments(RowKind::Numbers | RowKind::Chars | RowKind::Bools, offsets) => {
                    Some(offsets)
                }
                Shape::Segments(..) => {
                    self.report.omitted += 1;
                    continue;
                }
                _ => None,
            };
            let cost = data.len() + offsets.map_or(0, Vec::len);
            if cost > remaining || self.report.arrays.len() >= 64 {
                self.report.omitted += 1;
                continue;
            }
            remaining -= cost;
            self.report.arrays.push(Snapshot {
                name,
                plane_rows: if let Shape::Cube(h, _, _) = v.shape {
                    Some(h)
                } else {
                    None
                },
                cols: if let Shape::Cube(_, w, _) = v.shape {
                    w
                } else {
                    *cols
                },
                data: data.clone(),
                row_offsets: offsets.cloned(),
                chars: v.shape.char_items()
                    || matches!(v.shape, Shape::Segments(RowKind::Chars, _)),
                bools: matches!(
                    v.shape,
                    Shape::Bools | Shape::Cube(_, _, true) | Shape::Segments(RowKind::Bools, _)
                ),
            })
        }
    }
    pub fn stopped(&self) -> bool {
        self.report.stopped
    }
    pub fn record(
        &mut self,
        s: Span,
        a: &Action,
        char_cell: bool,
        inline: bool,
        declared_len: Option<usize>,
    ) -> Result<()> {
        let cfg = &self.config;
        let r = &mut self.report;
        if r.steps >= cfg.steps || self.start.elapsed().as_millis() >= cfg.timeout as u128 {
            return Err(err(
                s,
                format!(
                    "実行上限（{} ステップ / {} ms）に達しました",
                    cfg.steps, cfg.timeout
                ),
            ));
        }
        r.steps += 1;
        if let Action::Output { text } = a {
            if r.output.len() + text.len() >= 1024 * 1024 {
                return Err(err(s, "出力の上限は 1 MiB です"));
            }
            r.output.push_str(text);
            if !inline {
                r.output.push('\n');
            }
        }
        if !cfg.light {
            return Ok(());
        }
        r.stopped = r.steps == cfg.at;
        let line = s.start().line;
        let load = r.lines.entry(line).or_default();
        load.steps += 1;
        load.hits += usize::from(matches!(a, Action::LineExecuted));
        if let Action::FunctionEntered { function, .. } = a {
            self.stack.push(function.clone());
        }
        let function = self.stack.last().map_or("main", String::as_str);
        if !r.functions.contains_key(function) {
            r.functions.insert(function.to_string(), Load::default());
        }
        let load = r.functions.get_mut(function).unwrap();
        load.steps += 1;
        load.hits += usize::from(matches!(a, Action::FunctionEntered { .. }) || r.steps == 1);
        let (name, op, index, value) = match a {
            Action::FunctionReturned { .. } => {
                self.stack.pop();
                return Ok(());
            }
            Action::VariableDeclared { name, value } => (name, "宣言", None, scalar(value)),
            Action::VariableChanged { name, value } => (name, "変更", None, scalar(value)),
            Action::ArrayCreated { name, value, .. } => (
                name,
                "作成",
                None,
                declared_len.map_or_else(|| scalar(value), |n| format!("{n} 要素")),
            ),
            Action::ArrayWrite { name, index, value } => (
                name,
                "書込",
                Some(*index),
                value.map_or_else(
                    || "削除".into(),
                    |x| {
                        if char_cell {
                            format!(
                                "{:?}",
                                char::from_u32(x as u32).unwrap_or(char::REPLACEMENT_CHARACTER)
                            )
                        } else {
                            x.to_string()
                        }
                    },
                ),
            ),
            Action::ArrayRemove { name, index, value } => {
                (name, "削除", Some(*index), value.to_string())
            }
            Action::ArraySwap { name, left, right } => {
                (name, "交換", Some(*left), format!("↔ [{right}]"))
            }
            _ => return Ok(()),
        };
        let name = self.field_labels.get(name).unwrap_or(name);
        if (!cfg.variable.is_empty() && cfg.variable != *name)
            || (!cfg.function.is_empty()
                && cfg.function != self.stack.last().map_or("main", String::as_str))
        {
            return Ok(());
        }
        if self.range.is_some_and(|(lo, hi)| line < lo || line > hi) {
            return Ok(());
        }
        r.matched += 1;
        if (r.matched - 1).is_multiple_of(cfg.interval) && r.changes.len() < 10_000 {
            r.changes
                .push((r.steps, line, name.clone(), op, index, value));
        }
        Ok(())
    }
}
fn scalar(v: &Value) -> String {
    match v {
        Value::Composite(c) => c.display(),
        Value::Text(t) => format!("{} B", t.len()),
        Value::Array(a) | Value::Matrix { data: a, .. } => format!("{} 要素", a.len()),
        Value::Int(x) => x.to_string(),
        Value::Float(x) => format!("{x:?}"),
        Value::Bool(x) => x.to_string(),
        Value::Character(c) => c.to_string(),
        Value::Outcome(o) => format!("{o:?}"),
        Value::SomeTuple(row) => algovision_trace::some_tuple_label(row),
        Value::Optional(o) => format!("{o:?}"),
        Value::CharOptional(o) => format!("{o:?}"),
    }
}
pub fn run_profile(src: &str, stdin: &str, config: Config) -> Result<Report> {
    if stdin.len() > LARGE_INPUT
        || config.at > config.steps
        || (config.at != 0 && !config.light)
        || !(1..=5_000_000).contains(&config.steps)
        || !(1..=10_000).contains(&config.timeout)
        || !(1..=5_000_000).contains(&config.interval)
    {
        return Err(err(
            Span::call_site(),
            "入力は 4 MiB、ステップと間隔は 1〜500万、時間は 1〜10,000 ms です",
        ));
    }
    let mut p = Some(Recorder {
        field_labels: HashMap::new(),
        stride: 256,
        start: Instant::now(),
        config,
        report: Report::default(),
        stack: vec![],
        range: None,
    });
    execute_inner(src, stdin, &mut vec![], &mut p, None)?;
    let mut p = p.unwrap();
    if p.config.at != 0 && !p.report.stopped {
        return Err(err(Span::call_site(), "指定ステップは実行終了後です"));
    }
    p.report.ms = p.start.elapsed().as_secs_f64() * 1000.;
    Ok(p.report)
}
