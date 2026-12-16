import type { Event, Origin } from "../playback/types";
import type { Binding } from "./model";
// A queue and a square table alone are insufficient. Follow removed vertices
// through copies to row subscripts, then require pushes of actual neighbours.
export function traversal(events: Event[], all = events): Binding | undefined {
  const names = new Set<string>(),
    duplicates = new Set<string>();
  for (const e of events)
    if (e.kind === "ArrayCreated") {
      if (names.has(e.name)) duplicates.add(e.name);
      names.add(e.name);
    }
  const matrices = events.filter(
    (e): e is Extract<Event, { kind: "ArrayCreated" }> =>
      e.kind === "ArrayCreated" &&
      !duplicates.has(e.name) &&
      !Array.isArray(e.value) &&
      e.value.cols >= 2 &&
      e.value.data.length === e.value.cols ** 2 &&
      e.value.data.every((x) => x === 0 || x === 1),
  );
  if (matrices.length !== 1) return;
  const m = matrices[0];
  if (Array.isArray(m.value)) return;
  const n = m.value.cols;
  type Queue = {
    size: number;
    method?: string;
    current?: string;
    rows: Set<number>;
    edges: Set<number>;
    pushes: number;
    invalid: boolean;
    row?: number;
  };
  const qs = new Map<string, Queue>(),
    origin = new Map<number, { q: Queue; row: number; name?: string }>();
  function locate(o: Origin, depth = 0): ReturnType<typeof origin.get> {
    if (depth > 10) return;
    const known = origin.get(o.step);
    if (known) return known;
    const e = all[o.step - 1];
    if (!e || e.flow?.operator || e.flow?.partial) return;
    const src =
      e.kind === "FunctionEntered" && o.arg !== undefined
        ? e.flow?.args?.[o.arg]?.inputs
        : e.flow?.inputs;
    if (
      !src ||
      src.length !== 1 ||
      !["FunctionEntered", "FunctionReturned", "VariableDeclared"].includes(
        e.kind,
      )
    )
      return;
    return locate(src[0], depth + 1);
  }
  for (const e of events) {
    if (
      e.kind === "ArrayCreated" &&
      Array.isArray(e.value) &&
      !duplicates.has(e.name) &&
      e.value.length <= 1
    )
      qs.set(e.name, {
        size: e.value.length,
        rows: new Set(),
        edges: new Set(),
        pushes: 0,
        invalid: false,
      });
    if (e.kind === "VariableDeclared" || e.kind === "VariableChanged") {
      const inputs = e.flow?.inputs.map((o) => locate(o)).filter((x) => !!x);
      if (!e.flow?.operator && inputs?.length === 1) {
        const ref = inputs[0];
        if (ref && ref.row === e.value)
          origin.set(e.step, { ...ref, name: e.name });
      }
    }
    if (e.kind === "ArrayRead" && e.name === m.name) {
      const index = e.flow?.indices?.[0];
      const ref = index && locate(index);
      if (ref && ref.row === Math.floor(e.index / n) && ref.q.row === ref.row) {
        ref.q.rows.add(ref.row);
        ref.q.current = ref.name;
        if (e.value) ref.q.edges.add(e.index % n);
      }
    }
    if (!("name" in e)) continue;
    const q = qs.get(e.name);
    if (!q) continue;
    if (e.kind === "ArrayRemove") {
      if (q.size > 1) {
        const method =
          e.index === 0 ? "bfs" : e.index === q.size - 1 ? "dfs" : "";
        if (!method || (q.method && q.method !== method)) q.invalid = true;
        q.method = method;
      }
      q.size--;
      q.edges.clear();
      q.row = e.value;
      origin.set(e.step, { q, row: e.value });
    } else if (e.kind === "ArrayWrite") {
      if (e.value === null || e.index !== q.size) q.invalid = true;
      else if (q.row !== undefined) {
        if (!q.edges.has(e.value)) q.invalid = true;
        else q.pushes++;
      }
      q.size++;
    } else if (e.kind === "ArraySwap" || e.kind === "VariableChanged")
      q.invalid = true;
  }
  for (const [frontier, q] of qs) {
    if (q.invalid || q.rows.size < 2 || !q.method || q.pushes < 2) continue;
    return {
      name: m.name,
      origin: "auto",
      mode: "graph",
      fields: {
        method: q.method,
        frontier,
        ...(q.current ? { current: q.current } : {}),
      },
      reason:
        frontier +
        " の" +
        (q.method === "bfs" ? "先頭" : "末尾") +
        "から取り出した頂点で " +
        q.rows.size +
        " 行を参照。隣接先を末尾に追加",
    };
  }
}
