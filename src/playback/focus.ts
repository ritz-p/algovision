import type { Event } from "./types";
import type { Binding } from "../visualization/model";

// Filter viewing stops only. State replay still applies every event in the trace.
export function stops(events: Event[], spec?: Binding, tree = false) {
  const roles = spec?.fields ?? {};
  const updates = [
    roles.price,
    roles.dist,
    roles.a,
    roles.b,
    roles.c,
    roles.answer,
    roles.candidate,
    roles.hull,
    roles.cross,
    roles.side,
    roles.hit,
    roles.best,
    roles.squared,
    roles.radius,
    roles.sa,
    roles.fail,
    roles.output,
    roles.state,
    roles.hits,
    roles.component,
    roles.residual,
    roles.level,
    roles.z,
    roles.lazy,
    roles.width,
    roles.hash,
    roles.targetHash,
    roles.foundList,
    roles.delta,
    roles.seen,
    roles.terminal,
    roles.next,
    roles.red,
    roles.frontier,
    roles.chosen,
    roles.matched,
    roles.prefix,
    roles.other,
    roles.parent,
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
  const visible = events.filter((e) => {
    if (tree)
      return (
        e.kind === "FunctionEntered" ||
        e.kind === "FunctionReturned" ||
        e.kind === "Output" ||
        e.kind === "ExecutionFinished"
      );
    if (
      roles.kind === "BinaryHeap" &&
      e.kind === "VariableChanged" &&
      e.name === spec?.name
    )
      return true;
    if (
      roles.atlas &&
      (e.kind === "ArrayWrite" ||
        e.kind === "ArraySwap" ||
        e.kind === "ArrayRemove" ||
        (e.kind === "VariableChanged" &&
          [
            roles.row,
            roles.gap,
            roles.place,
            roles.width,
            roles.root,
            roles.result,
          ].includes(e.name)))
    )
      return true;
    switch (e.kind) {
      case "ArrayRead":
        return !!roles.segment && e.name === spec?.name;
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
          !spec ||
          e.name === roles.accumulator ||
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
  });
  if (spec?.mode !== "linked" || tree) return visible.map((e) => e.step);
  // A rotation detaches the pivot, attaches the old root, then reconnects
  // the new subtree. Keep the raw trace intact for single-step inspection.
  const link = (
    e: Event | undefined,
  ): e is Extract<Event, { kind: "ArrayWrite" }> =>
    e?.kind === "ArrayWrite" &&
    (e.name === roles.left || e.name === roles.right);
  const points: number[] = [];
  for (let i = 0; i < visible.length; i++) {
    const a = visible[i],
      b = visible[i + 1],
      c = visible[i + 2];
    if (
      link(a) &&
      link(b) &&
      a.name !== b.name &&
      a.index !== b.index &&
      b.value === a.index &&
      (link(c) || (c?.kind === "VariableChanged" && c.name === roles.root)) &&
      c.value === b.index
    ) {
      i += 2;
    }
    points.push(visible[i].step);
  }
  return points;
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
export function breakpoint(
  events: Event[],
  step: number,
  next: number,
  lines: number[],
) {
  if (!lines.length) return;
  for (let i = step; i < next; i++) {
    const e = events[i];
    if (e.kind === "LineExecuted" && lines.includes(e.line)) return e;
  }
}
