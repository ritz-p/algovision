import type { Event } from "../playback/types";
import type { InputGraph } from "./inputGraph";
import { reads } from "../explore/explain";

// Use evidence from the execution. In particular, never run a shortest-path
// algorithm on the input graph to fill gaps in the user's trace.
export function searchPath(
  events: Event[],
  g: InputGraph,
  step: number,
  offset: number,
  directed: boolean,
  target: number,
) {
  const edges = new Set<number>();
  for (const { from, to } of g.edges) {
    edges.add(from * g.n + to);
    if (!directed) edges.add(to * g.n + from);
  }
  const parent = new Map<number, number>(),
    distance = new Map<number, number>(),
    visited = new Map<number, number>();
  const pending = new Map<number, number>();
  let current: number | undefined;
  const valid = (v: number) => Number.isInteger(v) && v >= 0 && v < g.n;
  function link(u: number | undefined, v: number) {
    if (
      u === undefined ||
      u === v ||
      !valid(u) ||
      !valid(v) ||
      !edges.has(u * g.n + v)
    )
      return;
    parent.set(v, u);
  }
  const order: number[] = [];
  function visit(v: number) {
    if (!valid(v) || visited.has(v)) return;
    visited.set(v, order.length + 1);
    order.push(v);
    if (!parent.has(v)) link(pending.get(v), v);
  }
  for (let i = 0; i < Math.min(step, events.length); i++) {
    const e = events[i];
    if (
      (e.kind === "VariableDeclared" || e.kind === "VariableChanged") &&
      typeof e.value === "number" &&
      !e.input_span &&
      /^(u|cur|current|node|vertex|now|from|pos)$/i.test(e.name)
    ) {
      current = e.value - offset;
      if (valid(current)) visit(current);
    }
    if (e.kind !== "ArrayWrite" || e.value === null) continue;
    const v = e.index - offset;
    if (
      /^(q|queue|stack|todo|pending)$/i.test(e.name) &&
      current !== undefined &&
      !visited.has(e.value - offset)
    ) {
      pending.set(e.value - offset, current);
      continue;
    }
    if (!valid(v)) continue;
    if (/^(seen|visited|used)$/i.test(e.name) && e.value !== 0) {
      if (v !== current) link(current, v);
      visit(v);
    } else if (/^(dist|distance|cost)$/i.test(e.name)) {
      const inputs = reads(events, e).filter((r) => r.name === e.name);
      // A branchless relaxation writes even when the previous distance wins.
      // The first such write may read an initial value from the declaration.
      const previous =
        distance.get(v) ?? inputs.find((r) => r.index === e.index)?.value;
      distance.set(v, e.value);
      if (previous === e.value) continue;
      const candidates = inputs.filter((r) => r.index !== e.index);
      const choice = e.flow?.choice;
      const src = choice
        ? candidates.find((r) => r.step === choice[2])
        : candidates.length === 1
          ? candidates[0]
          : undefined;
      parent.delete(v);
      if (src && !e.flow?.partial) link(src.index - offset, v);
    } else if (/^(parent|prev|pred|pre)$/i.test(e.name)) {
      parent.delete(v);
      link(e.value - offset, v);
    }
  }
  const path: number[] = [],
    seen = new Set<number>();
  let v: number | undefined = target;
  while (v !== undefined && valid(v)) {
    if (seen.has(v)) {
      path.length = 0;
      break;
    }
    seen.add(v);
    path.push(v);
    v = parent.get(v);
  }
  if (path.length === 1 && !visited.has(target) && !distance.has(target))
    path.length = 0;
  path.reverse();
  const route = new Set<number>();
  for (let i = 1; i < path.length; i++) route.add(path[i - 1] * g.n + path[i]);
  return { order, visited, distance, path, route };
}
