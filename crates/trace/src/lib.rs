use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Array(Vec<i64>),
    Matrix { data: Vec<i64>, cols: usize },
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
#[derive(Debug, Serialize)]
pub struct ViewHint {
    pub mode: &'static str,
    pub reason: &'static str,
    pub fields: std::collections::BTreeMap<&'static str, String>,
}
#[derive(Debug, Serialize)]
pub struct Event {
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
    LoopStarted,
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
        value: i64,
    },
    ArrayWrite {
        name: String,
        index: usize,
        value: Option<i64>,
    },
    ArrayRemove {
        name: String,
        index: usize,
        value: i64,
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
