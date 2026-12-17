import type { Event, Variable } from "./types";

export type StepKind = "into" | "over" | "out" | "cursor";
export function destination(
  events: Event[],
  step: number,
  kind: StepKind,
  line?: number,
) {
  // Relative depth lets us skip nested calls without conflating recursion
  // with another activation of the same function.
  let depth = 0;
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
        v.type === "f64" ||
        typeof v.value === "number" ||
        typeof v.value === "boolean" ||
        (Array.isArray(v.value) &&
          v.value.length > 0 &&
          (v.type === "Vec<int>" || v.type.startsWith("[int;")))),
  );
}
