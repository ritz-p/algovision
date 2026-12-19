import { ReplayBatch, initial, type History } from "./history";
import type { Event, Variable } from "./types";

export type Anchor = {
  line: number;
  text: string;
  kind: Event["kind"];
  nth: number;
  name?: string;
};
export function remember(
  source: string,
  events: Event[],
  step: number,
): Anchor | undefined {
  const e = events[step - 1];
  if (!e || e.kind === "ExecutionFinished") return;
  const name = "name" in e ? e.name : undefined;
  const a = {
    line: e.line,
    text: source.split("\n")[e.line - 1]?.trim() ?? "",
    kind: e.kind,
    name,
    nth: 0,
  };
  for (let i = 0; i < step - 1; i++)
    if (events[i].line === a.line && same(a, events[i])) a.nth++;
  return a;
}
function same(a: Anchor, e: Event) {
  return e.kind === a.kind && (!a.name || ("name" in e && e.name === a.name));
}
export function resume(a: Anchor, source: string, events: Event[]) {
  const lines = source.split("\n");
  let line: number | undefined;
  for (let i = 0; i < lines.length; i++)
    if (
      a.text &&
      lines[i].trim() === a.text &&
      (line === undefined || Math.abs(i + 1 - a.line) < Math.abs(line - a.line))
    )
      line = i + 1;
  const at = line ?? a.line;
  const candidates = events.filter((e) => e.line === at && same(a, e));
  if (candidates.length)
    return candidates[Math.min(a.nth, candidates.length - 1)].step;
  let closest: Event | undefined;
  for (const e of events)
    if (
      e.kind === "LineExecuted" &&
      (!closest || Math.abs(e.line - at) < Math.abs(closest.line - at))
    )
      closest = e;
  return closest?.step ?? 0;
}

export type DataPoint = { name: string; row: number; column?: number };
export function parseCell(input: string): DataPoint | undefined {
  const m =
    /^([\p{ID_Start}_][\p{ID_Continue}_]*)\[(\d+)\](?:\[(\d+)\])?$/u.exec(
      input.trim(),
    );
  if (
    !m ||
    !Number.isSafeInteger(+m[2]) ||
    (m[3] && !Number.isSafeInteger(+m[3]))
  )
    return;
  return {
    name: m[1],
    row: +m[2],
    column: m[3] === undefined ? undefined : +m[3],
  };
}
function read(v: Variable | undefined, { row, column }: DataPoint) {
  if (!v || v.movedTo || !Array.isArray(v.value)) return;
  if (v.rowOffsets) {
    const lo = v.rowOffsets[row],
      hi = v.rowOffsets[row + 1];
    return column !== undefined && lo + column < hi
      ? v.value[lo + column]
      : undefined;
  }
  if (v.cols)
    return column !== undefined && column < v.cols
      ? v.value[row * v.cols + column]
      : undefined;
  return column === undefined ? v.value[row] : undefined;
}
export function changes(h: History, cell?: DataPoint) {
  const points: number[] = [];
  if (!cell) return points;
  const s = initial();
  const batch = new ReplayBatch();
  const current = () => s.vars.findLast((v) => v.name === cell.name);
  for (const e of h.events) {
    if (
      !("name" in e) ||
      e.name !== cell.name ||
      !(
        e.kind === "ArrayWrite" ||
        e.kind === "ArrayRemove" ||
        e.kind === "ArraySwap" ||
        e.kind === "VariableChanged"
      )
    ) {
      batch.apply(s, e);
      continue;
    }
    const before = current(),
      prev = read(before, cell);
    batch.apply(s, e);
    const after = current();
    if (
      before &&
      after &&
      before.scope === after.scope &&
      prev !== read(after, cell)
    )
      points.push(e.step);
  }
  return points;
}
