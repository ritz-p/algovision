import type { Event, Variable } from "./types";

export type StepKind =
  "into" | "over" | "out" | "cursor" | "backOver" | "backOut" | "previousTrue";
export function destination(
  events: Event[],
  step: number,
  kind: StepKind,
  line?: number,
) {
  // Relative depth lets us skip nested calls without conflating recursion
  // with another activation of the same function.
  let depth = 0;
  if (kind === "backOver" || kind === "backOut" || kind === "previousTrue") {
    for (let i = step - 1; i >= 0; i--) {
      const e = events[i];
      if (e.kind === "FunctionReturned") depth++;
      if (e.kind === "FunctionEntered") depth--;
      if (e.step === step) continue;
      if (kind === "previousTrue") {
        if (e.kind === "ConditionEvaluated" && e.result) return e.step;
      } else if (
        e.kind === "LineExecuted" &&
        (kind === "backOver" ? depth <= 0 : depth < 0)
      )
        return e.step;
    }
    return;
  }
  for (let i = step; i < events.length; i++) {
    const e = events[i];
    if (e.kind === "FunctionEntered") depth++;
    if (e.kind === "FunctionReturned") {
      depth--;
      if (kind !== "cursor" && depth < 0) return e.step;
    }
    if (e.kind !== "LineExecuted") continue;
    if (
      kind === "into" ||
      (kind === "over" && depth === 0) ||
      (kind === "cursor" && e.line === line)
    )
      return e.step;
  }
  return kind === "into" || kind === "over" ? events.length : undefined;
}
export function statement(events: Event[], step: number) {
  if (events[step - 1]?.kind === "LineExecuted") return step;
  return events.find((e, i) => i >= step && e.kind === "LineExecuted")?.step;
}
export function editable(vars: Variable[]) {
  return vars.filter(
    (v, i) =>
      !v.movedTo &&
      vars.findLastIndex((x) => x.name === v.name) === i &&
      (v.type === "int" ||
        v.type === "String" ||
        v.type === "char" ||
        v.type === "f64" ||
        typeof v.value === "number" ||
        typeof v.value === "boolean" ||
        (Array.isArray(v.value) &&
          v.value.length > 0 &&
          (/^(?:Vec(?:Deque)?<|\[int;|\d+ × \d+$)/.test(v.type) ||
            ["tuple", "VecDeque", "HashMap", "BTreeMap"].includes(v.type)))),
  );
}

export function isMap(v: Variable) {
  return ["HashMap", "BTreeMap"].includes(v.type);
}
export function cellLabel(v: Variable, i: number) {
  if (!Array.isArray(v.value)) return "";
  if (isMap(v)) return "[" + v.value[i - 1] + "]";
  if (v.type === "tuple") return "." + i;
  if (v.cols) return "[" + Math.floor(i / v.cols) + "][" + (i % v.cols) + "]";
  if (v.rowOffsets) {
    const row = v.rowOffsets.findLastIndex((x) => x <= i);
    return "[" + row + "][" + (i - v.rowOffsets[row]) + "]";
  }
  if (v.type.includes("<(")) {
    const w = v.type.split(",").length;
    return "[" + Math.floor(i / w) + "]." + (i % w);
  }
  return "[" + i + "]";
}
// Ignore locations and provenance so whitespace edits don't mask a value change.
export function firstDifference(a: Event[], b: Event[]) {
  const signature = (e: Event) =>
    JSON.stringify(e, (key, value) =>
      ["step", "line", "column", "flow"].includes(key) ? undefined : value,
    );
  for (let i = 0; i < Math.min(a.length, b.length); i++)
    if (signature(a[i]) !== signature(b[i])) return i;
  return a.length === b.length ? undefined : Math.min(a.length, b.length);
}

export function comparisonReady(count: number, error?: string) {
  return count > 0 || error !== undefined;
}
