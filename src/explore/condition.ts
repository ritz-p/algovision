import { watch, changedPrefix } from "./watch";
import { apply, initial, type History } from "../playback/history";
import type { Variable } from "../playback/types";

type Scalar = number | boolean | undefined;
type Operand = (vars: Variable[]) => Scalar;
const id = /^[\p{ID_Start}_][\p{ID_Continue}_]*$/u;
function operand(source: string): Operand {
  const s = source.trim();
  if (s === "true" || s === "false") return () => s === "true";
  if (/^-?\d+$/.test(s) && Number.isSafeInteger(Number(s)))
    return () => Number(s);
  const match = /^([^\s\[\]]+)\s*((?:\[\s*[^\[\]]+\s*\]\s*){0,2})$/u.exec(s);
  if (!match || !id.test(match[1]))
    throw Error("変数名・整数・真偽値・配列要素を指定してください");
  const indices = [...match[2].matchAll(/\[([^\]]+)\]/g)].map((m) =>
    operand(m[1]),
  );
  return (vars) => {
    const v = vars.findLast((v) => v.name === match[1]);
    if (!v || typeof v.value === "string") return;
    if (!Array.isArray(v.value)) return indices.length ? undefined : v.value;
    if (indices.length !== (v.cols ? 2 : 1)) return;
    const row = indices[0](vars),
      col = indices[1]?.(vars);
    if (typeof row !== "number" || row < 0 || row >= v.value.length) return;
    if (!v.cols) return v.value[row];
    if (typeof col !== "number" || col < 0 || col >= v.cols) return;
    return v.value[row * v.cols + col];
  };
}
// Small comparison grammar. User text is never passed to a JS evaluator.
export function condition(text: string) {
  if (text.length > 240) throw Error("条件は240文字以内で入力してください");
  const alternatives = text.split("||").map((group) =>
    group.split("&&").map((term) => {
      const parts = term.split(/(==|!=|>=|<=|<|>)/);
      if (parts.length !== 3)
        throw Error("比較式を入力してください（例　dist[4] == 5）");
      const a = operand(parts[0]),
        b = operand(parts[2]);
      return (vars: Variable[]) => {
        const x = a(vars),
          y = b(vars);
        if (x === undefined || y === undefined || typeof x !== typeof y)
          return false;
        switch (parts[1]) {
          case "==":
            return x === y;
          case "!=":
            return x !== y;
          case "<":
            return x < y;
          case ">":
            return x > y;
          case "<=":
            return x <= y;
          default:
            return x >= y;
        }
      };
    }),
  );
  return (vars: Variable[]) =>
    alternatives.some((g) => g.every((test) => test(vars)));
}
export function matches(h: History, text: string) {
  if (!text) return [];
  if (text.startsWith(changedPrefix)) {
    const expr = watch(text.slice(changedPrefix.length)),
      points: number[] = [],
      s = initial();
    let prev: number | boolean | undefined;
    for (const e of h.events) {
      apply(s, e);
      if (
        ![
          "FunctionEntered",
          "FunctionReturned",
          "ScopeExited",
          "VariableChanged",
          "VariableDeclared",
          "ArrayCreated",
          "ArrayWrite",
          "ArrayRemove",
          "ArraySwap",
        ].includes(e.kind)
      )
        continue;
      try {
        const now = expr(s.vars);
        if (prev !== undefined && now !== prev) points.push(e.step);
        prev = now;
      } catch {
        prev = undefined;
      }
    }
    return points;
  }
  const test = condition(text),
    state = initial(),
    points: number[] = [];
  let previous = false;
  for (const e of h.events) {
    const vars = state.vars,
      length = vars.length;
    apply(state, e);
    if (
      vars === state.vars &&
      length === vars.length &&
      !["VariableChanged", "ArrayWrite", "ArraySwap", "ArrayRemove"].includes(
        e.kind,
      )
    )
      continue;
    const met = test(state.vars);
    if (met && !previous) points.push(e.step);
    previous = met;
  }
  return points;
}
export function firstHit(points: number[], step: number, next: number) {
  let lo = 0,
    hi = points.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (points[mid] <= step) lo = mid + 1;
    else hi = mid;
  }
  const hit = points[lo];
  return hit !== undefined && hit <= next ? hit : undefined;
}
