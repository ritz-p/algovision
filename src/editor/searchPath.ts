import { minPairHeap, numericPairHeap, type Event } from "../playback/types";
import type { InputGraph } from "./inputGraph";
import { reads } from "../explore/explain";
import { trackBindings } from "./traceMaps";

const distanceName = /^(dist|distance|cost)$/i;
function newSearch(last: number, initial: number[] = []) {
  return {
    last,
    initial,
    parent: new Map<number, number>(),
    distance: new Map<number, number>(),
    visited: new Map<number, number>(),
    pending: new Map<number, number>(),
    current: undefined as number | undefined,
    order: [] as number[],
    settled: new Set<number>(),
    heap: undefined as number[] | undefined,
    picked: undefined as
      { vertex: number; cost: number; step: number } | undefined,
    relaxation: "",
  };
}
type Search = ReturnType<typeof newSearch>;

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
  const track = trackBindings<Search>();
  const sources = new Map<number, Search>();
  const buffers = trackBindings<number[]>();
  let buffer = new Map<string, number[]>();
  let active = new Map<string, Search>();
  // BFS and DFS can run without a distance array.
  const traversal = newSearch(0);
  let state = traversal;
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
    state.parent.set(v, u);
  }
  function visit(v: number) {
    const { visited, order, parent, pending } = state;
    if (!valid(v) || visited.has(v)) return;
    visited.set(v, order.length + 1);
    order.push(v);
    if (!parent.has(v)) link(pending.get(v), v);
  }
  for (let i = 0; i < Math.min(step, events.length); i++) {
    const e = events[i];
    const caller = active;
    active = track(e);
    buffer = buffers(e);
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) {
      if (e.hint?.fields.kind === minPairHeap) {
        // A move or clone can introduce a nonempty heap before its first pop.
        buffer.set(e.name, e.value);
        state.heap = e.value;
      } else if (/^(q|queue|stack|todo|pending)$/i.test(e.name)) {
        buffer.set(e.name, e.value.slice());
      }
    }
    if (e.kind === "VariableChanged" && Array.isArray(e.value)) {
      if (numericPairHeap(e.layout)) {
        const old = buffer.get(e.name);
        if (old && old.length > e.value.length) {
          const vertex = old[1] - offset,
            cost = old[0];
          state.picked = { vertex, cost, step: e.step };
          if (
            valid(vertex) &&
            (state.distance.get(vertex) ??
              state.initial[vertex + offset] ??
              cost) === cost
          ) {
            state.settled.add(vertex);
            state.current = vertex;
            visit(vertex);
          }
        }
        buffer.set(e.name, e.value);
        state.heap = e.value;
      } else if (buffer.has(e.name)) buffer.set(e.name, e.value.slice());
    }
    if (e.kind === "ArrayWrite" || e.kind === "ArrayRemove") {
      const data = buffer.get(e.name);
      if (data) {
        if (e.kind === "ArrayRemove") data.splice(e.index, 1);
        else if (e.value === null) data.pop();
        else data[e.index] = e.value;
      }
    }
    if (e.kind === "FunctionEntered") {
      // A borrowed parameter aliases the caller's array, even under a new name.
      e.args.forEach(([name, value], index) => {
        if (!Array.isArray(value)) return;
        const borrow = e.flow?.args?.[index]?.borrow;
        const original = borrow && caller.get(borrow.name);
        if (original) active.set(name, original);
        else if (distanceName.test(name))
          active.set(name, newSearch(e.step, value));
      });
    } else if (e.kind === "ArrayCreated" && distanceName.test(e.name)) {
      active.set(
        e.name,
        newSearch(e.step, Array.isArray(e.value) ? e.value : []),
      );
    }
    if (
      e.kind === "FunctionEntered" ||
      e.kind === "FunctionReturned" ||
      e.kind === "ScopeExited" ||
      e.kind === "ArrayCreated" ||
      e.kind === "VariableDeclared"
    ) {
      state = traversal;
      for (const candidate of active.values())
        if (candidate.last > state.last) state = candidate;
    }
    if (e.kind === "ArrayRead") {
      const binding = active.get(e.name);
      if (binding) sources.set(e.step, binding);
      continue;
    }
    if (
      (e.kind === "VariableDeclared" || e.kind === "VariableChanged") &&
      typeof e.value === "number" &&
      !e.input_span &&
      /^(u|cur|current|node|vertex|now|from|pos)$/i.test(e.name)
    ) {
      state.current = e.value - offset;
      visit(state.current);
    }
    if (e.kind !== "ArrayWrite" || e.value === null) continue;
    const binding = active.get(e.name);
    if (binding) {
      binding.last = e.step;
      state = binding;
    }
    const { current, visited, pending, distance, parent } = state;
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
      if (/^used$/i.test(e.name)) state.settled.add(v);
      if (v !== current) link(current, v);
      visit(v);
    } else if (binding) {
      // A heap mutation depends on earlier pushes. Those historical reads
      // are not operands of the current relaxation.
      const operands = reads(events, e).filter(
        (r) => r.step > (state.picked?.step ?? 0),
      );
      const inputs = operands.filter((r) => sources.get(r.step) === binding);
      // A branchless relaxation writes even when the previous distance wins.
      // The first such write may read an initial value from the declaration.
      const previous =
        distance.get(v) ?? inputs.find((r) => r.index === e.index)?.value;
      distance.set(v, e.value);
      state.relaxation =
        "頂点 " +
        (v + g.base) +
        "　" +
        (previous ?? "未設定") +
        " → " +
        e.value +
        (previous === e.value ? "（据え置き）" : "（更新）");
      if (previous === e.value) continue;
      const candidates = inputs.filter((r) => r.index !== e.index);
      const choice = e.flow?.choice;
      const src = choice
        ? candidates.find((r) => r.step === choice[2])
        : candidates.length === 1
          ? candidates[0]
          : undefined;
      parent.delete(v);
      // dist[v].min(d + cost) reads the destination, but d came from the heap.
      if (src && !e.flow?.partial) link(src.index - offset, v);
      else if (!candidates.length && state.picked && !e.flow?.partial) {
        const { vertex, cost } = state.picked;
        if (
          (state.distance.get(vertex) ?? state.initial[vertex + offset]) ===
            cost &&
          g.edges.some(
            (edge) =>
              edge.weight !== undefined &&
              cost + edge.weight === e.value &&
              operands.some(
                (r) =>
                  sources.get(r.step) !== binding && r.value === edge.weight,
              ) &&
              ((edge.from === vertex && edge.to === v) ||
                (!directed && edge.to === vertex && edge.from === v)),
          )
        )
          link(vertex, v);
      }
    } else if (/^(parent|prev|pred|pre)$/i.test(e.name)) {
      parent.delete(v);
      link(e.value - offset, v);
    }
  }
  const { order, visited, parent, distance } = state;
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
  const queue =
    Array.from(buffer.entries())
      .find(
        ([name, data]) =>
          data !== state.heap && /^(q|queue|stack|todo|pending)$/i.test(name),
      )?.[1]
      .map((v) => v - offset) ?? [];
  const heap = (state.heap ?? []).flatMap((cost, i, a) =>
    i % 2 === 0 ? [{ cost, vertex: a[i + 1] - offset }] : [],
  );
  const open = new Set([...queue, ...heap.map((p) => p.vertex)]);
  const closed = new Set(state.settled);
  if (state.heap === undefined)
    for (const v of order) if (!open.has(v)) closed.add(v);
  for (const v of distance.keys()) if (!closed.has(v)) open.add(v);
  for (const v of closed) open.delete(v);
  return {
    order,
    visited,
    distance,
    path,
    route,
    queue,
    heap,
    open,
    closed,
    picked: state.picked,
    relaxation: state.relaxation,
    priority: state.heap !== undefined,
  };
}
