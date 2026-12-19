export type Value = number | boolean | string | number[];
type Matrix = { data: number[]; cols: number };
export type TraceValue = Value | Matrix;
export function decodeValue(raw: TraceValue): { value: Value; cols?: number } {
  return typeof raw === "object" && !Array.isArray(raw)
    ? { value: raw.data, cols: raw.cols }
    : { value: raw };
}
type Access = { name: string; index: number; label?: string | null };
export type Origin = { step: number; index?: number; arg?: number };
export type Borrow = { name: string; scope: number; mutable: boolean };
export type Flow = {
  choice?: [number, number, number];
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
    kind?: string;
    row_offsets?: number[];
    moved?: [string, number];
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
      args: [string, TraceValue][];
    }
  | {
      kind: "FunctionReturned";
      id: number;
      function: string;
      result: TraceValue | null;
    }
  | {
      kind:
        "LineExecuted" | "LoopIteration" | "ScopeExited" | "ExecutionFinished";
    }
  | { kind: "LoopStarted"; depth: number }
  | { kind: "ConditionEvaluated"; result: boolean }
  | { kind: "VariableDeclared"; name: string; value: Value }
  | { kind: "VariableChanged"; name: string; value: TraceValue }
  | {
      kind: "ArrayCreated";
      name: string;
      value: number[] | Matrix;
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
  input_span?: [number, number];
  row_offsets?: number[];
  layout?:
    | keyof typeof tupleLayouts
    | "bool"
    | "charOption"
    | "refCharOption"
    | "inline"
    | "minPairs"
    | "firstReversePairs"
    | "minCharPairs"
    | "weighted"
    | "boolRows"
    | "charRows"
    | "chars";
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
  rowOffsets?: number[];
  previousCols?: number;
  previousRowOffsets?: number[];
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
function matrixText(
  data: number[],
  cols: number,
  render: (row: number[]) => string,
) {
  const rows = [];
  if (cols > 0)
    for (let i = 0; i < data.length; i += cols)
      rows.push(render(data.slice(i, i + cols)));
  return "[" + rows.join(", ") + "]";
}
export function format(raw: TraceValue): string {
  const { value, cols } = decodeValue(raw);
  if (!Array.isArray(value)) return String(value);
  return cols ? matrixText(value, cols, format) : "[" + value.join(", ") + "]";
}
export function charText(code: number) {
  if (
    !Number.isInteger(code) ||
    code < 0 ||
    code > 0x10ffff ||
    (code >= 0xd800 && code <= 0xdfff)
  )
    return "�";
  const ch = String.fromCodePoint(code);
  return ch === " "
    ? "␣"
    : JSON.stringify(ch).slice(1, -1).replace(/\\"/g, '"');
}
export function cellText(type: string, value: number) {
  if (
    type === "Vec<Vec<Vec<bool>>>" ||
    type === "Vec<bool>" ||
    type === "Vec<Vec<bool>>"
  )
    return String(Boolean(value));
  return type === "Vec<char>" ||
    type === "Vec<Vec<char>>" ||
    type === "Vec<String>"
    ? charText(value)
    : value;
}
export function charsText(data: number[]) {
  return (
    "[" +
    data.map((n) => "'" + charText(n).replace(/'/g, "\\'") + "'").join(", ") +
    "]"
  );
}
export const weightedRows = "Vec<Vec<(int,int)>>";
export const pairDeque = "VecDeque<(int,int)>";
export const tupleLayouts = {
  dequePairs: pairDeque,
  dequeTriples: "VecDeque<(int,int,int)>",
  dequeQuads: "VecDeque<(int,int,int,int)>",
  setPairs: "BTreeSet<(int,int)>",
  setTriples: "BTreeSet<(int,int,int)>",
  setQuads: "BTreeSet<(int,int,int,int)>",
  vecPairs: "Vec<(int,int)>",
  vecTriples: "Vec<(int,int,int)>",
  vecQuads: "Vec<(int,int,int,int)>",
};
export function sequenceType(layout?: Event["layout"]) {
  return layout && Object.hasOwn(tupleLayouts, layout)
    ? tupleLayouts[layout as keyof typeof tupleLayouts]
    : undefined;
}
export function tupleWidth(type?: string) {
  return type && Object.values(tupleLayouts).includes(type)
    ? type.split(",").length
    : 1;
}
export const minPairHeap = "ReversePair";
export const minCharPairHeap = "ReverseCharPair";
export function numericPairHeap(layout: Event["layout"]) {
  return layout === "minPairs" || layout === "firstReversePairs";
}
export function heapPair(data: number[], i: number, chars = false) {
  return "(" + (chars ? charText(data[i]) : data[i]) + ", " + data[i + 1] + ")";
}
// The trace stores adjacent vertex and cost cells. Display one edge per pair.
export function edgeLabels(row: number[], width = 2) {
  const labels: string[] = [];
  for (let i = 0; i < row.length; i += width) {
    labels.push("(" + row.slice(i, i + width).join(", ") + ")");
  }
  return labels;
}
export function previousText(v: Variable) {
  return v.previous === undefined
    ? ""
    : variableText({
        ...v,
        value: v.previous,
        rowOffsets: v.previousRowOffsets,
        cols: v.previousCols,
      });
}
export function variableText(v: Variable) {
  const data = v.value;
  const bools = (row: number[]) => "[" + row.map(Boolean).join(", ") + "]";
  if (
    Array.isArray(data) &&
    !v.rowOffsets &&
    (v.type === "Vec<Vec<Vec<bool>>>" ||
      v.type === "Vec<bool>" ||
      v.type === "Vec<Vec<bool>>")
  )
    return v.cols ? matrixText(data, v.cols, bools) : bools(data);
  if (v.type === minCharPairHeap && Array.isArray(data))
    return (
      "[" +
      Array.from({ length: data.length / 2 }, (_, i) =>
        heapPair(data, 2 * i, true),
      ).join(", ") +
      "]"
    );
  if (tupleWidth(v.type) > 1 && Array.isArray(data))
    return "[" + edgeLabels(data, tupleWidth(v.type)).join(", ") + "]";
  if (v.type === "Vec<char>" && Array.isArray(data)) return charsText(data);
  if (v.cols && Array.isArray(data))
    return matrixText(
      data,
      v.cols,
      v.type === "Vec<Vec<char>>" ? charsText : format,
    );
  if (!v.rowOffsets || !Array.isArray(data)) return format(data);
  const offsets = v.rowOffsets;
  const rows = offsets.slice(1).map((end, i) => {
    const row = data.slice(offsets[i], end);
    if (v.type === "Vec<Vec<char>>") return charsText(row);
    if (v.type === "Vec<Vec<bool>>") return bools(row);
    if (v.type === weightedRows) return "[" + edgeLabels(row).join(", ") + "]";
    return v.type === "Vec<Vec<int>>"
      ? format(row)
      : JSON.stringify(String.fromCodePoint(...row));
  });
  return "[" + rows.join(", ") + "]";
}
