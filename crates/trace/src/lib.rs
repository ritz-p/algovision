use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Composite(Composite),
    #[serde(serialize_with = "integer")]
    Int(i128),
    #[serde(serialize_with = "display_variant")]
    Float(f64),
    Bool(bool),
    #[serde(serialize_with = "display_variant")]
    Text(String),
    #[serde(serialize_with = "display_variant")]
    Character(char),
    #[serde(serialize_with = "display_variant")]
    Optional(Option<i128>),
    #[serde(serialize_with = "display_variant")]
    CharOptional(Option<char>),
    #[serde(serialize_with = "display_tuple")]
    SomeTuple(Vec<i128>),
    #[serde(serialize_with = "display_variant")]
    Outcome(Result<i128, i128>),
    #[serde(serialize_with = "integers")]
    Array(Vec<i128>),
    Matrix {
        #[serde(serialize_with = "integers")]
        data: Vec<i128>,
        cols: usize,
    },
}

/// Values whose fields cannot be represented by a flat integer grid. Keep the
/// element types during execution and serialize one Rust-style display value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Tuple,
    Vector,
    Queue,
    Set,
    OrderedSet,
    Map,
    Some,
}
#[derive(Debug, Clone)]
pub struct Composite {
    pub form: Form,
    pub items: Vec<Value>,
}
impl PartialEq for Composite {
    fn eq(&self, other: &Self) -> bool {
        if self.form != other.form || self.items.len() != other.items.len() {
            return false;
        }
        match self.form {
            Form::Set => self.items.iter().all(|item| other.items.contains(item)),
            Form::Map => self
                .items
                .chunks(2)
                .all(|pair| other.items.chunks(2).any(|p| p == pair)),
            _ => self.items == other.items,
        }
    }
}
impl Composite {
    pub fn display(&self) -> String {
        let (open, close) = match self.form {
            Form::Tuple => ("(", ")"),
            Form::Vector | Form::Queue => ("[", "]"),
            Form::Set | Form::OrderedSet | Form::Map => ("{", "}"),
            Form::Some => ("Some(", ")"),
        };
        let mut out = open.to_string();
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                out.push_str(if self.form == Form::Map && i % 2 == 1 {
                    ": "
                } else {
                    ", "
                });
            }
            out.push_str(&match item {
                Value::Int(x) => x.to_string(),
                Value::Float(x) => format!("{x:?}"),
                Value::Text(x) => format!("{x:?}"),
                Value::Bool(x) => x.to_string(),
                Value::Character(x) => format!("{x:?}"),
                Value::Optional(x) => format!("{x:?}"),
                Value::CharOptional(x) => format!("{x:?}"),
                Value::SomeTuple(x) => some_tuple_label(x),
                Value::Outcome(x) => format!("{x:?}"),
                Value::Array(x) => format!("{x:?}"),
                Value::Composite(c) => c.display(),
                Value::Matrix { data, cols } => {
                    format!("{:?}", data.chunks(*cols).collect::<Vec<_>>())
                }
            });
        }
        out.push_str(close);
        out
    }
}
impl Serialize for Composite {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.display())
    }
}

// Keep the original JSON number format in the safe range. Outside it,
// a decimal string survives JSON.parse and replay without rounding.
struct Exact(i128);
impl Serialize for Exact {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        integer(&self.0, out)
    }
}
fn integer<S: serde::Serializer>(n: &i128, out: S) -> Result<S::Ok, S::Error> {
    if n.unsigned_abs() <= 9_007_199_254_740_991 {
        out.serialize_i64(*n as i64)
    } else {
        out.collect_str(n)
    }
}
pub fn integers<S: serde::Serializer>(values: &[i128], out: S) -> Result<S::Ok, S::Error> {
    out.collect_seq(values.iter().copied().map(Exact))
}
fn operands<S: serde::Serializer>(values: &Option<[i128; 2]>, out: S) -> Result<S::Ok, S::Error> {
    values.map(|pair| pair.map(Exact)).serialize(out)
}
fn optional_integer<S: serde::Serializer>(n: &Option<i128>, out: S) -> Result<S::Ok, S::Error> {
    n.map(Exact).serialize(out)
}

pub fn some_tuple_label(row: &[i128]) -> String {
    format!(
        "Some(({}))",
        row.iter()
            .map(i128::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn display_tuple<S: serde::Serializer>(row: &[i128], out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&some_tuple_label(row))
}
fn display_variant<T: std::fmt::Debug, S: serde::Serializer>(
    v: &T,
    out: S,
) -> Result<S::Ok, S::Error> {
    out.serialize_str(&format!("{v:?}"))
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Diagnostic {
    #[serde(flatten)]
    pub at: Location,
    pub message: String,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Access {
    pub name: String,
    pub index: usize,
    pub label: Option<String>,
}
/// Optional evidence for a default renderer. The execution trace remains usable without it.
#[derive(Debug, Clone, Serialize)]
pub struct ViewHint {
    pub mode: &'static str,
    pub reason: &'static str,
    pub fields: std::collections::BTreeMap<&'static str, String>,
}
/// A producer in this execution. An argument and a cell distinguish multiple
/// results of the same event (function entry or swap).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Origin {
    pub step: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arg: Option<usize>,
}
#[derive(Debug, Serialize)]
pub struct Borrow {
    pub name: String,
    pub scope: usize,
    pub mutable: bool,
}
#[derive(Debug, Default, Serialize)]
pub struct Argument {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_offsets: Option<Vec<usize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<(String, usize)>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub direct_binding: bool,
    pub inputs: Vec<Origin>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<Vec<Origin>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borrow: Option<Borrow>,
    pub partial: bool,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Inputs {
    /// Direct min/max reads (left, right, selected step).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice: Option<[usize; 3]>,
    pub inputs: Vec<Origin>,
    /// Inputs used to select a cell or key, or both positions for a swap.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub indices: Vec<Origin>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<Vec<Origin>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<(String, usize)>,
    /// The expression reads one binding directly (including a dereference).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub direct_binding: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<&'static str>,
    /// Evaluated operands of the outermost arithmetic operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(serialize_with = "operands")]
    pub operands: Option<[i128; 2]>,
    pub partial: bool,
}
#[derive(Debug, Default, Serialize)]
pub struct Flow {
    #[serde(flatten)]
    pub data: Inputs,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<Argument>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guard: Option<usize>,
}
#[derive(Debug, Serialize)]
pub struct Event {
    /// Updated row boundaries after a push into an adjacency list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_offsets: Option<Vec<usize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Half-open UTF-8 byte range in the original standard input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_span: Option<[usize; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<Flow>,
    pub step: usize,
    #[serde(flatten)]
    pub at: Location,
    pub scope: usize,
    #[serde(flatten)]
    pub action: Action,
}
#[derive(Debug, Serialize)]
#[serde(tag = "kind")]
pub enum Action {
    FunctionEntered {
        id: usize,
        parent: usize,
        function: String,
        args: Vec<(String, Value)>,
    },
    FunctionReturned {
        id: usize,
        function: String,
        result: Option<Value>,
    },
    LineExecuted,
    LoopStarted {
        depth: usize,
    },
    LoopIteration,
    ConditionEvaluated {
        result: bool,
    },
    VariableDeclared {
        name: String,
        value: Value,
    },
    ArrayCreated {
        name: String,
        value: Value,
        fixed: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        hint: Option<ViewHint>,
    },
    VariableChanged {
        name: String,
        value: Value,
    },
    ArrayRead {
        name: String,
        index: usize,
        #[serde(serialize_with = "integer")]
        value: i128,
    },
    ArrayWrite {
        name: String,
        index: usize,
        #[serde(serialize_with = "optional_integer")]
        value: Option<i128>,
    },
    ArrayRemove {
        name: String,
        index: usize,
        #[serde(serialize_with = "integer")]
        value: i128,
    },
    ArraySwap {
        name: String,
        left: usize,
        right: usize,
    },
    Comparison {
        left: Option<Access>,
        right: Option<Access>,
        lhs: Value,
        rhs: Value,
        op: String,
        result: bool,
    },
    ScopeExited,
    Output {
        text: String,
    },
    ExecutionFinished,
}
#[derive(Debug, Serialize)]
pub struct Failure {
    #[serde(flatten)]
    pub error: Diagnostic,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<Event>,
}
