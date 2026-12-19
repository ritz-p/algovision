import { reads } from "../explore/explain";
import { transition } from "../explore/transition";
import {
  minPairHeap,
  numericPairHeap,
  weightedRows,
  type Event,
} from "../playback/types";
import type { InputGraph } from "./inputGraph";
import type { inputIndex } from "./inputLab";

export function gridInput(stdin: string) {
  const lines = stdin
    .trim()
    .split(/\r?\n/)
    .map((l) => l.trim());
  if (!/^\d+\s+\d+$/.test(lines[0])) return;
  const [h, w] = lines[0].split(/\s+/).map(Number);
  const rows = lines.slice(1).map((s) => Array.from(s));
  if (
    h < 1 ||
    w < 1 ||
    h * w > 1024 ||
    rows.length !== h ||
    rows.some((r) => r.length !== w || r.some((c) => /\s/.test(c)))
  )
    return;
  return { rows, h, w };
}
type Point = { step: number; index: number };
// A call isolates the caller's names. Leaving a nested scope restores just
// those names that were redeclared inside it.
export function trackBindings<T>(
  replace?: (value: T, step: number, scope: number) => void,
) {
  let active = new Map<string, T>();
  const callers: Map<string, T>[] = [];
  const shadows = new Map<number, Map<string, T | undefined>>();
  return (e: Event) => {
    if (e.kind === "FunctionEntered") {
      callers.push(active);
      active = new Map();
    } else if (e.kind === "FunctionReturned") {
      active = callers.pop() ?? new Map();
    } else if (e.kind === "ScopeExited") {
      for (const [name, previous] of shadows.get(e.scope) ?? []) {
        if (previous === undefined) active.delete(name);
        else active.set(name, previous);
      }
      shadows.delete(e.scope);
    } else if (e.kind === "ArrayCreated" || e.kind === "VariableDeclared") {
      const frame = shadows.get(e.scope) ?? new Map<string, T | undefined>();
      const previous = active.get(e.name);
      if (previous !== undefined) replace?.(previous, e.step, e.scope);
      if (!frame.has(e.name)) frame.set(e.name, previous);
      shadows.set(e.scope, frame);
      active.delete(e.name);
    }
    return active;
  };
}
export function gridSteps(events: Event[], rows: string[][]) {
  const codes = rows.flat().map((c) => c.codePointAt(0)!);
  const track = trackBindings<boolean>(),
    steps: Point[] = [];
  for (const e of events) {
    const arrays = track(e);
    if (e.kind === "ArrayCreated") {
      const data = Array.isArray(e.value) ? e.value : e.value.data;
      if (
        data.length === codes.length &&
        (data.every((x, i) => x === codes[i]) ||
          (!Array.isArray(e.value) &&
            e.value.cols === rows[0].length &&
            /^(dist|seen|visited|grid|board|field|maze|cost)$/i.test(e.name)))
      )
        arrays.set(e.name, true);
    }
    if (
      (e.kind === "ArrayRead" || e.kind === "ArrayWrite") &&
      arrays.has(e.name)
    )
      steps.push({ step: e.step, index: e.index });
  }
  return steps;
}
export type Move = { step: number; from: number; to?: number; line?: number };
export function graphSteps(
  events: Event[],
  g: InputGraph,
  directed: boolean,
  offset: number,
) {
  const steps: Move[] = [],
    track = trackBindings<{ offsets: number[]; weighted: boolean }>();
  const lookup = new Map<number, number>();
  const heaps = trackBindings<number[]>();
  for (const e of g.edges) {
    const key = e.from * g.n + e.to;
    if (!lookup.has(key)) lookup.set(key, e.line);
    const reverse = e.to * g.n + e.from;
    if (!directed && !lookup.has(reverse)) lookup.set(reverse, e.line);
  }
  let current: number | undefined;
  function point(step: number, from: number, to?: number) {
    if (from < 0 || from >= g.n) return;
    if (to !== undefined && (to < 0 || to >= g.n)) return;
    const line = to === undefined ? undefined : lookup.get(from * g.n + to);
    if (to !== undefined && line === undefined) return;
    steps.push({ step, from, to, line });
  }
  for (const e of events) {
    const lists = track(e);
    const queues = heaps(e);
    if (
      e.kind === "VariableChanged" &&
      numericPairHeap(e.layout) &&
      Array.isArray(e.value)
    ) {
      const previous = queues.get(e.name);
      const data = e.value;
      // The sum of vertices differs by the sole inserted/removed item.
      const sum = (a: number[]) =>
        a.reduce((s, x, i) => (i % 2 ? s + BigInt(x) : s), 0n);
      const vertex =
        previous && previous.length > data.length
          ? previous[1]
          : Number(sum(data) - sum(previous ?? []));
      if (vertex !== undefined) point(e.step, vertex - offset);
      queues.set(e.name, e.value);
    }
    if (e.kind === "ArrayCreated" && e.hint) {
      const { kind, labels } = e.hint.fields;
      if (kind === minPairHeap && Array.isArray(e.value))
        queues.set(e.name, e.value);
      if (kind === "Vec<Vec<int>>" || kind === weightedRows)
        lists.set(e.name, {
          offsets: labels.split(",").map(Number),
          weighted: kind === weightedRows,
        });
    }
    if (e.kind === "VariableChanged" && e.row_offsets) {
      lists.set(e.name, {
        offsets: e.row_offsets,
        weighted: e.layout === "weighted",
      });
    }
    if (e.kind === "ArrayRead") {
      const list = lists.get(e.name);
      if (list && list.offsets.length === g.n + 1 + offset) {
        const { offsets, weighted } = list;
        if (weighted && e.index % 2) continue;
        const row = offsets.findIndex((x) => x > e.index) - 1 - offset;
        point(e.step, row, e.value - offset);
      }
    }
    if (
      (e.kind === "VariableDeclared" || e.kind === "VariableChanged") &&
      typeof e.value === "number" &&
      !e.input_span
    ) {
      const v = e.value - offset;
      if (/^(u|cur|current|node|vertex|now|from|pos)$/i.test(e.name)) {
        current = v;
        point(e.step, v);
      } else if (/^(v|to|next|neighbor|nxt)$/i.test(e.name)) {
        if (current !== undefined) point(e.step, current, v);
        else point(e.step, v);
      }
    }
    if (
      e.kind === "ArrayWrite" &&
      /^(dist|distance|visited|seen|cost|used)$/i.test(e.name)
    ) {
      const v = e.index - offset;
      const last = steps.at(-1);
      if (last?.to === v) point(e.step, last.from, v);
      else point(e.step, v);
    }
  }
  return steps;
}
export type DPChange = {
  explanation?: string;
  chosen?: number;
  formula?: string;
  step: number;
  index: number;
  sources: { index: number; step: number; value: number }[];
};
export type Table = {
  name: string;
  scope: number;
  created: number;
  replaced?: number;
  cols: number;
  changes: DPChange[];
};
export function dpTables(events: Event[]) {
  const track = trackBindings<Table>((previous, step, scope) => {
    if (previous.scope === scope) previous.replaced = step;
  });
  const bindings = new Map<number, Table>();
  const found = new Set<Table>(),
    writers = new Map<number, Table>();
  for (const e of events) {
    const active = track(e);
    if (e.kind === "ArrayCreated" || e.kind === "VariableDeclared") {
      if (e.kind === "ArrayCreated" && !e.hint?.fields.kind)
        active.set(e.name, {
          name: e.name,
          scope: e.scope,
          created: e.step,
          cols: Array.isArray(e.value) ? 0 : e.value.cols,
          changes: [],
        });
    }
    if (e.kind === "ArrayRead") {
      const table = active.get(e.name);
      if (table) bindings.set(e.step, table);
    }
    if (e.kind !== "ArrayWrite" || e.value === null) continue;
    const t = active.get(e.name);
    if (!t) continue;
    const sameTable = (r: Extract<Event, { kind: "ArrayRead" }>) =>
      bindings.get(r.step) === t;
    const choice = e.flow?.choice;
    const decision = choice ? undefined : transition(events, e, t.cols);
    // The old destination is a contribution in an in-place sum, even though
    // a self-update alone is not evidence of a transition between cells.
    let deps = reads(events, e, choice ? "all" : "computed").filter(sameTable);
    if (!deps.length && t.cols && (decision?.decision ?? -1) >= 0)
      deps = reads(events, e).filter(sameTable);
    if (!deps.some((r) => r.index !== e.index)) continue;
    let chosen: number | undefined;
    if (
      choice &&
      !e.flow?.partial &&
      deps.length === 2 &&
      choice.slice(0, 2).every((s) => deps.some((r) => r.step === s))
    ) {
      chosen = choice[2];
      found.add(t);
    } else if (
      decision &&
      decision.decision >= 0 &&
      decision.chosen.indices.length === 1
    ) {
      chosen = deps.find((r) => r.index === decision.chosen.indices[0])?.step;
    } else if (
      deps.length === 1 &&
      !choice &&
      e.flow?.operator === "+" &&
      // Compound assignments link the old cell directly to its writer
      // instead of emitting a separate ArrayRead.
      !e.flow.inputs.some((origin) => origin.index !== undefined) &&
      !e.flow.partial
    ) {
      chosen = deps[0].step;
    }
    t.changes.push({
      explanation:
        decision?.decision !== undefined && decision.decision >= 0
          ? decision.pair
              .map(
                (p, i) =>
                  p.formula +
                  (i === decision.decision ? "（採用）" : "（不採用）"),
              )
              .join(" ／ ") +
            "　" +
            decision.comparison
          : choice && chosen && deps.length === 2
            ? (deps[0].value === deps[1].value
                ? "同値のため評価時の選択を使用"
                : deps.find((r) => r.step === chosen)!.value ===
                    Math.min(...deps.map((r) => r.value))
                  ? "小さい候補を採用"
                  : "大きい候補を採用") +
              "　" +
              deps
                .map(
                  (r) =>
                    r.value + (r.step === chosen ? "（採用）" : "（不採用）"),
                )
                .join(" ／ ")
            : !chosen && e.flow?.operator === "+" && deps.length > 1
              ? "加算に複数の値が寄与　" + deps.map((r) => r.value).join("、")
              : undefined,
      chosen,
      formula: e.flow?.expression,
      step: e.step,
      index: e.index,
      sources: deps.map(({ step, index, value }) => ({ step, index, value })),
    });
    if (deps.some((r) => r.flow?.inputs.some((o) => writers.get(o.step) === t)))
      found.add(t);
    writers.set(e.step, t);
  }
  return [...found];
}
// Follow the actual writer of the chosen read, even if that cell was overwritten later.
export function dpRoute(events: Event[], table: Table, change?: DPChange) {
  const path: number[] = [];
  if (!change) return path;
  const byStep = new Map(table.changes.map((c) => [c.step, c]));
  path.push(change.index);
  while (change?.chosen) {
    const read = change.sources.find((s) => s.step === change?.chosen);
    if (!read) break;
    path.push(read.index);
    const writer = events[read.step - 1]?.flow?.inputs[0]?.step;
    if (!writer || writer >= change.step) break;
    change = byStep.get(writer);
  }
  return path.reverse();
}
export function latest<T extends { step: number }>(steps: T[], step: number) {
  let a = 0,
    b = steps.length;
  while (a < b) {
    const mid = (a + b) >>> 1;
    if (steps[mid].step <= step) a = mid + 1;
    else b = mid;
  }
  return steps[a - 1] as T | undefined;
}
export function destination(
  stdin: string,
  events: Event[],
  ranges: ReturnType<typeof inputIndex>,
  pos: number,
) {
  const candidates = ranges
    .filter((r) => pos >= r.start && pos < r.end)
    .sort((a, b) => a.end - a.start - (b.end - b.start) || b.step - a.step);
  for (const r of candidates) {
    const e = events[r.step - 1];
    if (!e || !("name" in e)) continue;
    let label = e.name;
    // next() advances the iterator first. Follow the actual read's provenance
    // to its consuming binding, including a single cell of a collected Vec.
    if (e.kind === "VariableChanged") {
      for (let i = e.step; i < events.length; i++) {
        const next = events[i];
        if (next.kind === "LineExecuted" || next.kind === "ScopeExited") break;
        if (next.kind === "ArrayCreated") {
          const index =
            next.flow?.cells?.findIndex((cell) =>
              cell.some((o) => o.step === e.step),
            ) ?? -1;
          if (index >= 0)
            return { label: next.name + "[" + index + "]", step: next.step };
        }
        if (
          (next.kind === "VariableDeclared" || next.kind === "ArrayWrite") &&
          next.flow?.inputs.some((o) => o.step === e.step)
        ) {
          return {
            label:
              next.name +
              (next.kind === "ArrayWrite" ? "[" + next.index + "]" : ""),
            step: next.step,
          };
        }
      }
    }
    if (e.kind === "ArrayCreated") {
      const text = stdin.slice(r.start, r.end);
      const parts = Array.from(text.matchAll(/\S+/gu));
      const k = parts.findIndex(
        (m) =>
          m.index! <= pos - r.start && pos - r.start < m.index! + m[0].length,
      );
      if (k < 0) continue;
      const data = Array.isArray(e.value) ? e.value : e.value.data;
      const kind = e.hint?.fields.kind;
      const offsets =
        Array.isArray(e.value) && e.hint?.fields.labels
          ? e.hint.fields.labels.split(",").map(Number)
          : undefined;
      const characters = parts.length === 1 ? Array.from(parts[0][0]) : [];
      if (offsets && kind === "Vec<String>") {
        const i = k - (parts.length - offsets.length + 1);
        label += i >= 0 ? "[" + i + "]" : " の長さ";
      } else if (offsets && kind === "Vec<Vec<char>>") {
        const i = k - (parts.length - offsets.length + 1);
        label +=
          i >= 0
            ? "[" +
              i +
              "][" +
              Array.from(text.slice(parts[k].index, pos - r.start)).length +
              "]"
            : " の長さ";
      } else if (offsets && kind === "Vec<Vec<int>>") {
        const head = parts.length - data.length - offsets.length + 1;
        let start = head;
        if (k < head) label += " の行数";
        for (let i = 0; i < offsets.length - 1; i++) {
          const len = offsets[i + 1] - offsets[i];
          if (k === start) {
            label += "[" + i + "] の長さ";
            break;
          }
          if (k > start && k <= start + len) {
            label += "[" + i + "][" + (k - start - 1) + "]";
            break;
          }
          start += len + 1;
        }
      } else if (
        parts.length === 1 &&
        Array.isArray(e.value) &&
        characters.length === data.length &&
        data.every((v, i) => v === characters[i].codePointAt(0))
      ) {
        label +=
          "[" +
          Array.from(text.slice(parts[0].index, pos - r.start)).length +
          "]";
      } else if (
        !Array.isArray(e.value) &&
        parts.length === data.length / e.value.cols &&
        parts.every(
          (p) => Array.from(p[0]).length === (e.value as { cols: number }).cols,
        )
      ) {
        label +=
          "[" +
          k +
          "][" +
          Array.from(text.slice(parts[k].index, pos - r.start)).length +
          "]";
      } else if (
        parts.length === data.length ||
        parts.length === data.length + 1
      ) {
        const i = k - (parts.length - data.length);
        label +=
          i < 0
            ? " の長さ"
            : Array.isArray(e.value)
              ? "[" + i + "]"
              : "[" +
                Math.floor(i / e.value.cols) +
                "][" +
                (i % e.value.cols) +
                "]";
      }
    } else if (e.kind === "ArrayWrite") label += "[" + e.index + "]";
    return { label, step: r.step };
  }
}
