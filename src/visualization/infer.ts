import { diagram, sweeps } from "./patterns";
import { weighted, reads } from "../explore/explain";
import { transition } from "../explore/transition";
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
function recurrenceTables(events: Event[], all: Event[]) {
  // Require a chain of calculated states. Transposing, swapping rows or
  // propagating a copy across a row also moves values between distinct cells.
  const grids = new Map<string, number>();
  const updates = new Set<number>();
  const recurrences = new Set<string>();
  for (const e of events) {
    if (
      e.kind === "ArrayCreated" &&
      e.hint?.mode === "grid" &&
      !e.hint.fields.algorithm &&
      !Array.isArray(e.value)
    )
      grids.set(e.name, e.value.cols);
    if (e.kind !== "ArrayWrite" || recurrences.has(e.name)) continue;
    const cols = grids.get(e.name);
    if (!cols) continue;
    const other = (r: Extract<Event, { kind: "ArrayRead" }>) =>
      r.name === e.name && r.index !== e.index;
    let sources = reads(all, e, "computed").filter(other);
    if (!sources.length) {
      // A min/max recurrence can select an unchanged value, even on a tie.
      const choice = transition(all, e, cols);
      if (!choice || choice.decision < 0) continue;
      sources = reads(all, e).filter(other);
    }
    if (!sources.length) continue;
    if (sources.some((r) => r.flow?.inputs.some((o) => updates.has(o.step))))
      recurrences.add(e.name);
    updates.add(e.step);
  }
  return recurrences;
}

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
  const recurrences = recurrenceTables(events, all);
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
      !Array.isArray(e.value) &&
      recurrences.has(e.name)
    ) {
      view.fields = { ...view.fields, method: "dp" };
      view.reason =
        "表のセルを演算や比較で更新し、その結果を別セルの計算に再利用";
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
  const detected = main ? diagram(source, events) : undefined;
  if (detected) {
    primary = detected;
    byName.set(detected.name, detected);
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
  for (const [fn, names] of sweeps(events)) {
    const frame = frames.get(fn);
    if (!frame) continue;
    for (const name of names) {
      const prior = frame.byName.get(name);
      if (
        prior &&
        (prior.mode !== "bars" ||
          prior.origin === "comment" ||
          prior.fields.algorithm)
      )
        continue;
      const view: Binding = {
        name,
        mode: "bars",
        origin: "auto",
        fields: { ...prior?.fields, method: "bubble" },
        reason:
          "隣接要素を順に比較し、条件に応じて交換。先頭からの走査を複数回確認",
      };
      frame.byName.set(name, view);
      if (!frame.primary || frame.primary === prior) frame.primary = view;
    }
  }
  const root = frames.get("main")!;
  const nested = [...frames.values()].find(
    (f) => f.primary?.mode === "graph" || f.primary?.fields.method,
  );
  return { ...root, primary: root.primary ?? nested?.primary, frames };
}
export const methods: Record<string, string> = {
  bubble: "バブルソート",
  bfs: "幅優先探索",
  dfs: "深さ優先探索",
  dijkstra: "ダイクストラ法",
  astar: "A* 探索",
  dp: "動的計画法",
};
