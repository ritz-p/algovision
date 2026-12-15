import { weighted, reads } from "../explore/explain";
import type { Event } from "../playback/types";
import { binding, modes, type Binding, type Mode } from "./model";

const priority: Record<Mode, number> = {
  linked: 6,
  chain: 6,
  trie: 6,
  record: 3,
  forest: 6,
  heap: 6,
  maze: 5,
  graph: 7,
  tree: 4,
  cells: 3,
  grid: 3,
  heat: 3,
  access: 3,
  queue: 2,
  stack: 2,
  list: 2,
  bars: 1,
};
function identify(
  source: string,
  events: Event[],
  all: Event[],
  main: boolean,
) {
  const explicit = binding(source);
  const byName = new Map<string, Binding>();
  const declared = new Set<string>();
  let primary: Binding | undefined;
  const transitions = new Map<string, Set<number>>();
  const grids = new Set(
    events.flatMap((e) =>
      e.kind === "ArrayCreated" &&
      e.hint?.mode === "grid" &&
      !e.hint.fields.algorithm
        ? [e.name]
        : [],
    ),
  );
  for (const e of events) {
    if (e.kind !== "ArrayWrite" || !grids.has(e.name)) continue;
    const targets = transitions.get(e.name) ?? new Set<number>();
    if (
      targets.size < 2 &&
      reads(all, e).some((r) => r.name === e.name && r.index !== e.index)
    )
      targets.add(e.index);
    transitions.set(e.name, targets);
  }
  for (const e of events) {
    if (e.kind !== "ArrayCreated") continue;
    declared.add(e.name);
    if (!e.hint || !Object.hasOwn(modes, e.hint.mode)) continue;
    const view: Binding = {
      ...e.hint,
      name: e.name,
      mode: e.hint.mode as Mode,
      origin: "auto",
    };
    if (
      view.mode === "grid" &&
      !view.fields.algorithm &&
      !Array.isArray(e.value)
    ) {
      if ((transitions.get(e.name)?.size ?? 0) >= 2) {
        view.fields = { ...view.fields, method: "dp" };
        view.reason = "同じ表の計算済みセルを読み、複数の別セルに遷移";
      }
    }
    byName.set(e.name, view);
    if (
      !primary ||
      view.fields.algorithm ||
      (!primary.fields.algorithm &&
        priority[view.mode] > priority[primary.mode]) ||
      (!primary.fields.algorithm &&
        view.mode === "grid" &&
        (view.fields.path || view.fields.method === "dp") &&
        primary.mode === "grid")
    )
      primary = view;
  }
  if (
    main &&
    !primary?.fields.algorithm &&
    (primary?.mode !== "graph" ||
      (!primary.fields.distance &&
        !primary.fields.method &&
        !!primary.fields.frontier)) &&
    primary?.mode !== "maze"
  ) {
    const candidate = weighted(all);
    if (
      candidate &&
      (primary?.mode !== "graph" || candidate.name === primary.name)
    ) {
      const fields = {
        ...byName.get(candidate.name)?.fields,
        ...candidate.fields,
      };
      // A relaxation alone is not enough to infer Dijkstra's algorithm.
      const ranked = events.some(
        (e) =>
          e.kind === "Comparison" &&
          ["<", ">"].includes(e.op) &&
          e.left?.name === fields.distance &&
          e.right?.name === fields.distance,
      );
      if (fields.frontier && fields.seen && ranked) {
        fields.method = "dijkstra";
        candidate.reason =
          "待機中の距離を比較し、関数や一時変数を経由した辺の緩和を確認";
      }
      primary = { ...candidate, fields };
      byName.set(candidate.name, primary);
    }
  }
  if (explicit && declared.has(explicit.name)) {
    primary = explicit;
    byName.set(primary.name, primary);
  }
  return { primary, byName };
}

export function infer(source: string, events: Event[]) {
  const stack = ["main"],
    groups = new Map<string, Event[]>([["main", []]]);
  for (const e of events) {
    if (e.kind === "FunctionEntered") {
      stack.push(e.function);
      continue;
    }
    if (e.kind === "FunctionReturned") {
      stack.pop();
      continue;
    }
    const key = stack.at(-1)!;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key)!.push(e);
  }
  const frames = new Map(
    Array.from(groups, ([fn, group]) => [
      fn,
      identify(source, group, events, fn === "main"),
    ]),
  );
  const root = frames.get("main")!;
  const nested = [...frames.values()].find(
    (f) => f.primary?.mode === "graph" || f.primary?.fields.method,
  );
  return { ...root, primary: root.primary ?? nested?.primary, frames };
}
export const methods: Record<string, string> = {
  bfs: "幅優先探索",
  dfs: "深さ優先探索",
  dijkstra: "ダイクストラ法",
  astar: "A* 探索",
  dp: "動的計画法",
};
