import { reduction, extrema, reversal } from "./reduction";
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

// Require a second write to consume the *written* cell, not just a
// syntactically similar subscript. Follow helper arguments and temporaries.
function linearChains(events: Event[], all: Event[]) {
  const chains = new Map<number, string>(),
    found = new Map<string, string>();
  for (const e of events) {
    if (e.kind !== "ArrayWrite" || e.value === null || found.has(e.name))
      continue;
    const deps = reads(all, e, "computed");
    const self = deps.filter((r) => r.name === e.name);
    if (!self.length || self.some((r) => r.index >= e.index)) continue;
    const prev = self.find((r) => r.index === e.index - 1);
    if (!prev) continue;
    const external = deps.find(
      (r) =>
        r.name !== e.name && (r.index === e.index || r.index === e.index - 1),
    );
    const kind = self.some((r) => r.index === e.index - 2)
      ? "twoBack"
      : external
        ? "scan"
        : "";
    if (!kind) continue;
    chains.set(e.step, kind);
    if (prev.flow?.inputs.some((o) => chains.get(o.step) === kind))
      found.set(e.name, kind);
  }
  return found;
}
// The UI shares one view per function. Evidence about a local binding
// must still come from a single invocation, including across recursive calls.
type FunctionHistory = { events: Event[]; calls: Event[][] };

function detectFold(calls: Event[][], all: Event[]) {
  for (const detect of [reduction, extrema, reversal]) {
    for (const call of calls) {
      const match = detect(call, all);
      if (match) return match;
    }
  }
}

function identify(
  source: string,
  { events, calls }: FunctionHistory,
  all: Event[],
  main: boolean,
) {
  const explicit = binding(source);
  const byName = new Map<string, Binding>();
  const declared = new Set<string>();
  let primary: Binding | undefined;
  const chains = linearChains(events, all);
  const recurrences = recurrenceTables(events, all);
  for (const e of events) {
    if (e.kind !== "ArrayCreated") continue;
    declared.add(e.name);
    const hint =
      e.hint ??
      (chains.has(e.name) ? { mode: "cells", fields: {} } : undefined);
    if (!hint || !Object.hasOwn(modes, hint.mode)) continue;
    const view: Binding = {
      ...hint,
      name: e.name,
      mode: hint.mode as Mode,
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
    const method = chains.get(e.name);
    if (
      method &&
      Array.isArray(e.value) &&
      ["bars", "cells"].includes(view.mode) &&
      !view.fields.algorithm &&
      !view.fields.method
    ) {
      view.mode = "cells";
      view.fields = { ...view.fields, method };
      view.reason =
        method === "twoBack"
          ? "直前の2セルを演算し、書き込んだ結果を次のセルで再利用"
          : "別の配列の入力と直前の更新値を連続して演算";
    }
    byName.set(e.name, view);
    if (
      !primary ||
      view.fields.algorithm ||
      (method && !primary.fields.algorithm && primary.mode === "bars") ||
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
  const fold = detectFold(calls, all);
  if (
    fold &&
    (!primary ||
      (!primary.fields.method &&
        !primary.fields.algorithm &&
        ["bars", "cells"].includes(primary.mode)))
  ) {
    primary = fold;
    byName.set(fold.name, fold);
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
  const groups = new Map<string, FunctionHistory>();
  function enter(fn: string) {
    const group: FunctionHistory = groups.get(fn) ?? { events: [], calls: [] };
    groups.set(fn, group);
    const call: Event[] = [];
    group.calls.push(call);
    return { group, call };
  }
  const stack = [enter("main")];
  for (const e of events) {
    if (e.kind === "FunctionEntered") {
      stack.push(enter(e.function));
    } else if (e.kind === "FunctionReturned") {
      stack.pop();
    } else {
      const { group, call } = stack.at(-1)!;
      group.events.push(e);
      call.push(e);
    }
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
  reverse: "配列の反転",
  maxScan: "最大値の更新",
  minScan: "最小値の更新",
  sum: "累積和",
  product: "積の計算",
  xor: "累積 XOR",
  twoBack: "直前2項の漸化式",
  scan: "累積計算",
  bubble: "バブルソート",
  bfs: "幅優先探索",
  dfs: "深さ優先探索",
  dijkstra: "ダイクストラ法",
  astar: "A* 探索",
  dp: "動的計画法",
};
