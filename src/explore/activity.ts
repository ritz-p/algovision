import { apply, initial, type History } from "../playback/history";
import {
  format,
  cellText,
  charsText,
  type Event,
  type Variable,
  type Value,
} from "../playback/types";
import { detail, labels } from "../playback/describe";
import type { Target } from "../inspector/flow";

export type Selection =
  | { line: number }
  | (Target & { label?: string; indices?: number[]; showReads?: boolean });
export type Row = { event: Event; change: string; read: boolean };
const key = (v: Target) => v.scope + "/" + v.name;
const lookup = (vars: Variable[], name: string) =>
  vars.findLast((v) => v.name === name);
const cell = (v: Value | undefined, i?: number) =>
  Array.isArray(v) && i !== undefined ? v[i] : v;
function short(v: Value | undefined, type: string) {
  if (v === undefined) return "—";
  if (typeof v === "number") return String(cellText(type, v));
  if (
    Array.isArray(v) &&
    (type === "Vec<char>" ||
      type === "Vec<Vec<char>>" ||
      type === "Vec<String>")
  ) {
    return v.length > 12
      ? charsText(v.slice(0, 10)) + " … " + v.length + "件"
      : charsText(v);
  }
  if (Array.isArray(v) && v.length > 12)
    return "[" + v.slice(0, 10).join(", ") + " … " + v.length + "件]";
  return format(v);
}

export function rows(h: History, t: Selection): Row[] {
  if ("line" in t)
    return h.onLine(t.line).map((e) => ({
      event: e,
      change: detail(e) || labels[e.kind],
      read: e.kind === "ArrayRead",
    }));
  const s = initial(),
    out: Row[] = [];
  // An isolated vertex has an empty group, distinct from selecting the whole array.
  if (t.indices?.length === 0) return [];
  const idx = t.indices?.[0] ?? t.index;
  const selected = (i: number) =>
    t.indices ? t.indices.includes(i) : idx === undefined || i === idx;
  for (const event of h.events) {
    const e = event;
    const named = "name" in e && e.name === t.name;
    const previous = named ? lookup(s.vars, t.name) : undefined;
    apply(s, e);
    if (!named && e.kind !== "FunctionEntered") continue;
    const v = lookup(s.vars, t.name);
    if (!v || v.scope !== t.scope) continue;
    if (e.kind === "ArrayRead") {
      if (selected(e.index))
        out.push({
          event,
          read: true,
          change: v.cols
            ? e.name +
              "[" +
              Math.floor(e.index / v.cols) +
              "][" +
              (e.index % v.cols) +
              "] = " +
              cellText(v.type, e.value)
            : detail(e),
        });
      continue;
    }
    if (v.changed !== e.step) continue;
    if (idx !== undefined) {
      if (e.kind === "ArrayWrite" && !selected(e.index)) continue;
      if (e.kind === "ArraySwap" && !selected(e.left) && !selected(e.right))
        continue;
      if (e.kind === "ArrayRemove" && idx < e.index) continue;
    }
    const pos =
      t.indices && e.kind === "ArrayWrite"
        ? e.index
        : t.indices && e.kind === "ArraySwap"
          ? selected(e.left)
            ? e.left
            : e.right
          : idx;
    const before =
        previous?.scope === v.scope ? cell(previous.value, pos) : undefined,
      after = cell(v.value, pos);
    if (before === undefined && after === undefined) continue;
    out.push({
      event,
      read: false,
      change:
        before === undefined
          ? "初期値 " + short(after, v.type)
          : short(before, previous?.type ?? "") + " → " + short(after, v.type),
    });
  }
  return out;
}

// Index each event by the binding that received it, not the innermost block.
const cache = new WeakMap<History, Map<string, Event[]>>();
export function accesses(h: History, v: Variable, step: number) {
  let map = cache.get(h);
  if (!map) {
    map = new Map();
    const state = initial();
    for (const e of h.events) {
      apply(state, e);
      if (
        !("name" in e) ||
        ![
          "ArrayRead",
          "ArrayWrite",
          "ArraySwap",
          "ArrayRemove",
          "VariableChanged",
        ].includes(e.kind)
      )
        continue;
      const item = lookup(state.vars, e.name);
      if (!item || !Array.isArray(item.value)) continue;
      const id = key(item);
      if (!map.has(id)) map.set(id, []);
      map.get(id)!.push(e);
    }
    cache.set(h, map);
  }
  const counts = Array.from(
    { length: Array.isArray(v.value) ? v.value.length : 0 },
    () => ({ r: 0, w: 0 }),
  );
  for (const e of map.get(key(v)) ?? []) {
    if (e.step > step) break;
    if (e.kind === "ArrayRead" && counts[e.index]) counts[e.index].r++;
    if (
      (e.kind === "ArrayWrite" || e.kind === "ArrayRemove") &&
      counts[e.index]
    )
      counts[e.index].w++;
    if (e.kind === "ArraySwap")
      for (const i of new Set([e.left, e.right]))
        if (counts[i]) {
          counts[i].r++;
          counts[i].w++;
        }
    if (e.kind === "VariableChanged" && Array.isArray(e.value))
      for (let i = 0; i < Math.min(e.value.length, counts.length); i++)
        counts[i].w++;
  }
  return counts;
}
