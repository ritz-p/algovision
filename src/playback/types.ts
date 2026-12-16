export type Value = number | boolean | string | number[];
type Access = { name: string; index: number; label?: string | null };
export type Origin = { step: number; index?: number; arg?: number };
export type Borrow = { name: string; scope: number; mutable: boolean };
export type Flow = {
  inputs: Origin[];
  indices?: Origin[];
  cells?: Origin[][];
  expression?: string;
  moved?: [string, number];
  direct_binding?: boolean;
  operator?: string;
  operands?: [number, number];
  guard?: number;
  partial: boolean;
  args?: {
    direct_binding?: boolean;
    inputs: Origin[];
    cells?: Origin[][];
    borrow?: Borrow;
    partial: boolean;
  }[];
};
type Action =
  | {
      kind: "FunctionEntered";
      id: number;
      parent: number;
      function: string;
      args: [string, Value][];
    }
  | {
      kind: "FunctionReturned";
      id: number;
      function: string;
      result: Value | null;
    }
  | {
      kind:
        "LineExecuted" | "LoopIteration" | "ScopeExited" | "ExecutionFinished";
    }
  | { kind: "LoopStarted"; depth: number }
  | { kind: "ConditionEvaluated"; result: boolean }
  | { kind: "VariableDeclared"; name: string; value: Value }
  | { kind: "VariableChanged"; name: string; value: Value }
  | {
      kind: "ArrayCreated";
      name: string;
      value: number[] | { data: number[]; cols: number };
      fixed: boolean;
      hint?: { mode: string; reason: string; fields: Record<string, string> };
    }
  | { kind: "ArrayRead"; name: string; index: number; value: number }
  | { kind: "ArrayWrite"; name: string; index: number; value: number | null }
  | { kind: "ArrayRemove"; name: string; index: number; value: number }
  | { kind: "ArraySwap"; name: string; left: number; right: number }
  | {
      kind: "Comparison";
      left: Access | null;
      right: Access | null;
      lhs: Value;
      rhs: Value;
      op: string;
      result: boolean;
    }
  | { kind: "Output"; text: string };
export type Event = Action & {
  flow?: Flow;
  step: number;
  scope: number;
  line: number;
  column: number;
};
export type Diagnostic = {
  history?: Event[];
  line: number;
  column: number;
  message: string;
};
export type Variable = {
  name: string;
  scope: number;
  value: Value;
  previous?: Value;
  movedTo?: string;
  type: string;
  cols?: number;
  keys?: number[];
  changed: number;
  cells?: Origin[];
  arg?: number;
};
export type State = {
  calls: {
    entry: Extract<Event, { kind: "FunctionEntered" }>;
    caller: Variable[];
  }[];
  vars: Variable[];
  comparisons: number;
  swaps: number;
  reads: number;
  writes: number;
  outputs: number[];
};
export const format = (value: Value) =>
  Array.isArray(value) ? "[" + value.join(", ") + "]" : String(value);
