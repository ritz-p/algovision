import type { Event } from "./types";
import type { Binding } from "../visualization/model";

// Filter viewing stops only. State replay still applies every event in the trace.
export function stops(events: Event[], spec?: Binding, tree = false) {
  const roles = spec?.fields ?? {};
  const updates = [
    roles.seen,
    roles.head,
    roles.root,
    roles.left,
    roles.right,
    roles.spanning,
    roles.degree,
    roles.total,
    roles.order,
    roles.reached,
    roles.target,
    roles.path,
    roles.distance,
    roles.found,
    ...(roles.range ?? "").split(","),
  ];
  return events
    .filter((e) => {
      if (tree)
        return (
          e.kind === "FunctionEntered" ||
          e.kind === "FunctionReturned" ||
          e.kind === "Output" ||
          e.kind === "ExecutionFinished"
        );
      switch (e.kind) {
        case "ArrayCreated":
          return !spec || e.name === spec.name;
        case "ArrayWrite":
        case "ArrayRemove":
        case "ArraySwap":
          return !spec || e.name === spec.name || updates.includes(e.name);
        case "Comparison":
          return (
            (!spec ||
              (spec.mode !== "maze" &&
                spec.mode !== "graph" &&
                spec.mode !== "grid")) &&
            [e.left, e.right].some((a) => a && (!spec || a.name === spec.name))
          );
        case "VariableDeclared":
        case "VariableChanged":
          return (
            (!roles.spanning && e.name === roles.current) ||
            updates.includes(e.name)
          );
        case "FunctionEntered":
        case "FunctionReturned":
        case "Output":
        case "ExecutionFinished":
          return true;
        default:
          return false;
      }
    })
    .map((e) => e.step);
}
export function jump(points: number[], step: number, dir: number) {
  let lo = 0,
    hi = points.length;
  const bound = dir > 0 ? step + 1 : step;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (points[mid] < bound) lo = mid + 1;
    else hi = mid;
  }
  return dir > 0 ? (points[lo] ?? step) : (points[lo - 1] ?? 0);
}
