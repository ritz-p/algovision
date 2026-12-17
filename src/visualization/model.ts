import { transition } from "../explore/transition";
import type { Event, Variable } from "../playback/types";
export const modes = {
  bars: "棒グラフ",
  record: "フィールド",
  trie: "Trie",
  chain: "連結リスト",
  cells: "セル",
  stack: "スタック",
  queue: "キュー",
  list: "リスト",
  tree: "二分木",
  heap: "ヒープ",
  forest: "Union-Find",
  linked: "動的な木",
  graph: "グラフ",
  grid: "グリッド",
  heat: "値のヒートマップ",
  access: "アクセス頻度",
  maze: "迷路",
};
export type Mode = keyof typeof modes;
export type Binding = {
  mode: Mode;
  reason?: string;
  origin?: "auto" | "comment" | "gui";
  name: string;
  fields: Record<string, string>;
};
export type ArrayVar = Omit<Variable, "value"> & { value: number[] };
export function binding(source: string): Binding | undefined {
  const parts = source
    .match(/^\s*\/\/\s*@viz\s+([^\r\n]+)/m)?.[1]
    .trim()
    .split(/\s+/);
  if (!parts || parts.length < 2 || !Object.hasOwn(modes, parts[0])) return;
  const [mode, name, ...args] = parts;
  return {
    mode: mode as Mode,
    origin: "comment",
    reason: "コード中の @viz で指定",
    name,
    fields: Object.fromEntries(
      args.filter((a) => a.includes("=")).map((a) => a.split("=", 2)),
    ),
  };
}
export function highlights(e: Event | undefined, name: string) {
  if (e?.kind === "Comparison")
    return [e.left, e.right]
      .filter((a) => a?.name === name)
      .map((a) => a!.index);
  if (e?.kind === "ArraySwap" && e.name === name) return [e.left, e.right];
  if ((e?.kind === "ArrayRead" || e?.kind === "ArrayWrite") && e.name === name)
    return [e.index];
  return [];
}
export const colors: Record<string, string> = {
  Comparison: "var(--yellow)",
  ArraySwap: "var(--red)",
  ArrayWrite: "var(--purple)",
  ArrayRemove: "var(--red)",
  ArrayRead: "var(--mint)",
  ExecutionFinished: "var(--mint)",
};
export function overlay(vars: Variable[], spec?: Binding) {
  const values = new Map(vars.map((v) => [v.name, v.value]));
  const number = (name?: string) => {
    const v = values.get(name ?? "");
    return typeof v === "number" ? v : undefined;
  };
  const fields = spec?.fields ?? {};
  const scalar = (role: string) => number(fields[role]);
  const array = (role: string) => {
    const v = values.get(fields[role]);
    return Array.isArray(v) ? v : [];
  };
  const [lo, hi] = (fields.range ?? "").split(",").map(number);
  return {
    lo,
    algorithm: fields.algorithm,
    component: array("component"),
    residual: array("residual"),
    level: array("level"),
    delta: scalar("delta"),
    fields,
    kind: fields.kind,
    labels: (fields.labels ?? "").split(","),
    red: array("red"),
    chosen: array("chosen"),
    other: scalar("other"),
    next: array("next"),
    nextName: fields.next,
    terminal: array("terminal"),
    segment: fields.segment === "true",
    matched: scalar("matched"),
    hi: hi !== undefined && fields.inclusive === "true" ? hi + 1 : hi,
    head: scalar("head"),
    headName: fields.head,
    neighbors: fields.neighbors === "true",
    current: scalar("current"),
    target: scalar("target"),
    goal: scalar("goal"),
    found: scalar("found"),
    path: array("path"),
    seen: array("seen"),
    frontier: array("frontier").slice(Math.max(0, scalar("head") ?? 0)),
    distance: array("distance"),
    estimate: array("estimate"),
    distanceName: fields.distance,
    previousName: fields.previous,
    pointer: fields.current,
    root: scalar("root"),
    left: array("left"),
    right: array("right"),
    leftName: fields.left,
    rightName: fields.right,
    rootName: fields.root,
    operations: array("operations"),
    row: scalar("row"),
    reached: array("reached"),
    spanning: array("spanning"),
    degree: array("degree"),
    order: array("order"),
    total: scalar("total"),
    degreeName: fields.degree,
    spanningName: fields.spanning,
  };
}
export type Overlay = ReturnType<typeof overlay>;
export type ViewProps = {
  v: ArrayVar;
  event?: Event;
  info: Overlay;
  mode: Mode;
};
export function arrayFocus(
  e: Event | undefined,
  name: string,
  info: Overlay,
  i: number,
) {
  const hit = info.found === i;
  const operand =
    e?.kind === "Comparison"
      ? [e.left, e.right].find((a) => a?.name === name && a.index === i)
      : null;
  const label = hit
    ? "一致"
    : (operand?.label ?? (i === info.current ? info.pointer : undefined));
  const outside =
    info.lo !== undefined &&
    info.hi !== undefined &&
    (i < info.lo || i >= info.hi);
  return { hit, label, outside };
}
export function changes(v: ArrayVar, event?: Event) {
  if (!event || !("name" in event) || event.name !== v.name) return;
  if (event.kind === "ArrayRemove")
    return { index: event.index, value: event.value, added: false };
  if (event.kind === "ArrayWrite" && Array.isArray(v.previous)) {
    if (event.value === null)
      return {
        index: event.index,
        value: v.previous[event.index],
        added: false,
      };
    if (v.value.length > v.previous.length)
      return { index: event.index, value: event.value, added: true };
  }
}
export function preview(events: Event[], spec?: Binding) {
  const first = events.find(
    (e) => e.kind === "ArrayCreated" && (!spec || spec.name === e.name),
  );
  const compare = events.find(
    (e) =>
      e.kind === "Comparison" &&
      (e.left || e.right) &&
      (!spec || highlights(e, spec.name).length),
  );
  if (spec?.fields.kind === "BinaryHeap") {
    return events
      .filter(
        (e) =>
          e.kind === "VariableChanged" &&
          e.name === spec.name &&
          Array.isArray(e.value),
      )
      .reduce(
        (best, e) =>
          e.kind === "VariableChanged" &&
          Array.isArray(e.value) &&
          e.value.length > best.length
            ? { step: e.step, length: e.value.length }
            : best,
        { step: first?.step ?? 0, length: 0 },
      ).step;
  }
  if (spec?.fields.atlas) {
    const changes = events.filter(
      (e) =>
        e.kind === "ArrayWrite" ||
        e.kind === "ArraySwap" ||
        e.kind === "ArrayRemove",
    );
    const ratio = spec.fields.atlas === "sudoku" ? 0.9 : 0.65;
    return changes[Math.floor(changes.length * ratio)]?.step ?? events.length;
  }
  if (spec?.fields.algorithm) {
    const f = spec.fields;
    const key: Record<string, string> = {
      mincost: f.price,
      matching: f.total,
      lca: f.a,
      bitdp: f.candidate,
      hull: f.hull,
      intersection: f.hit,
      closest: f.squared,
      manacher: f.radius,
      suffix: f.sa,
      aho: f.hits,
    };
    if (Object.hasOwn(key, f.algorithm)) {
      const edits = events.filter(
        (e) =>
          "name" in e &&
          e.name === key[f.algorithm] &&
          [
            "VariableDeclared",
            "VariableChanged",
            "ArraySwap",
            "ArrayWrite",
          ].includes(e.kind),
      );
      if (f.algorithm === "manacher") {
        const writes = edits.filter(
          (e) => e.kind === "ArrayWrite" && e.value !== null && e.value > 0,
        );
        const last = writes.sort(
          (a, b) =>
            Number("value" in b && b.value) - Number("value" in a && a.value),
        )[0];
        if (last) return last.step;
      }
      if (f.algorithm === "suffix") {
        const swaps = edits.filter((e) => e.kind === "ArraySwap");
        if (swaps.length) return swaps[Math.floor(swaps.length * 0.68)].step;
      }
      const chosen = edits[Math.floor(edits.length * 0.68)];
      if (chosen) return chosen.step;
    }
    const moments = events.filter((e) =>
      e.kind === "ArrayWrite"
        ? [f.component, f.z, f.lazy, f.foundList].includes(e.name) && !!e.value
        : e.kind === "VariableChanged" &&
          e.name === f.total &&
          !f.component &&
          !f.lazy,
    );
    if (moments.length) return moments[Math.floor(moments.length * 0.57)].step;
  }
  if (spec) {
    const changed = events.filter(
      (e) => e.kind === "ArrayWrite" && e.name === spec.name,
    );
    if (
      spec.mode === "linked" ||
      spec.mode === "forest" ||
      spec.mode === "heap" ||
      spec.fields.degree ||
      spec.fields.spanning ||
      spec.fields.reached
    ) {
      const keys = [
        spec.fields.root,
        spec.fields.left,
        spec.fields.right,
        spec.fields.total,
        spec.fields.order,
        spec.fields.reached,
      ];
      const moments = events.filter(
        (e) =>
          (e.kind === "ArraySwap" && e.name === spec.name) ||
          ((e.kind === "VariableChanged" || e.kind === "ArrayWrite") &&
            (keys.includes(e.name) ||
              (spec.mode === "forest" && e.name === spec.name))),
      );
      if (spec.mode === "linked" && moments.length) {
        // Prefer a checkpoint emitted by the program after relinking. Avoid
        // showing a partially detached branch during a multi-write rotation.
        const checkpoints = events.filter(
          (e) =>
            e.kind === "Output" && e.step < moments[moments.length - 1].step,
        );
        if (checkpoints.length)
          return checkpoints[Math.floor(checkpoints.length * 0.68)].step;
      }
      if (spec.mode === "heap")
        return (
          (events.find((e) => e.kind === "Output") ?? moments[0] ?? first)
            ?.step ?? 0
        );
      return (moments[Math.floor(moments.length * 0.68)] ?? first)?.step ?? 0;
    }
    if (["chain", "trie", "record"].includes(spec.mode) || spec.fields.chosen) {
      const hits = events.filter(
        (e) =>
          "name" in e &&
          (e.kind === "ArrayWrite" || e.kind === "VariableChanged") &&
          [
            spec.name,
            spec.fields.chosen,
            spec.fields.current,
            spec.fields.terminal,
          ].includes(e.name),
      );
      return (hits[Math.floor(hits.length * 0.72)] ?? first)?.step ?? 0;
    }
    if (
      spec.mode === "grid" &&
      spec.fields.method === "dp" &&
      first?.kind === "ArrayCreated" &&
      !Array.isArray(first.value)
    ) {
      const cols = first.value.cols;
      const choice = changed
        .slice(Math.floor(changed.length / 2))
        .find((e) => e.kind === "ArrayWrite" && transition(events, e, cols));
      if (choice) return choice.step;
    }
    if (spec.mode === "grid")
      return (
        (
          changed
            .slice(Math.floor(changed.length / 2))
            .find((e) => e.kind === "ArrayWrite" && e.value !== 0) ??
          changed[0] ??
          first
        )?.step ?? 0
      );
    if (spec.fields.pattern)
      return (
        (
          events.find(
            (e) => e.kind === "Comparison" && highlights(e, spec.name).length,
          ) ?? first
        )?.step ?? 0
      );
    if (spec.mode === "queue" || spec.mode === "stack")
      return (changed[3] ?? changed[0] ?? first)?.step ?? 0;
    if (spec.mode === "maze" || spec.mode === "graph") {
      const stops = events.filter(
        (e) => e.kind === "VariableDeclared" && e.name === spec.fields.current,
      );
      return (stops[Math.floor(stops.length / 2)] ?? first)?.step ?? 0;
    }
  }
  return (
    (
      compare ??
      first ??
      events.findLast(
        (e) => e.kind === "VariableDeclared" || e.kind === "VariableChanged",
      )
    )?.step ?? 0
  );
}
// Show reads since the preceding write. This is an access history, not data-flow inference.
export function recentReads(
  events: Event[],
  event: Event | undefined,
  name: string,
) {
  const read = new Set<number>();
  if (event?.kind !== "ArrayWrite" || event.name !== name) return read;
  for (let i = event.step - 2; i >= 0; i--) {
    const e = events[i];
    if (!("name" in e) || e.name !== name) continue;
    if (e.kind !== "ArrayRead") break;
    read.add(e.index);
  }
  return read;
}
// Distances outside the safe JSON number range are decimal strings on the wire.
export function distanceSum(g: number | string, h: number | string) {
  return (BigInt(g) + BigInt(h)).toString();
}
export function knownDistance(info: Overlay, i: number) {
  const value: unknown = info.distance[i];
  const valid =
    typeof value === "string" ? /^-?\d+$/.test(value) : Number.isFinite(value);
  return (
    valid && (info.reached.length ? !!info.reached[i] : info.distance[i] >= 0)
  );
}
