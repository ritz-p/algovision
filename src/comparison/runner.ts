import { samples } from "../samples";
import { History } from "../playback/history";
import type { Event, Value } from "../playback/types";
import { execute } from "../engine";
import { measurements, type Measurement } from "./metrics";

export const sorts = samples.filter((s) => s.file.endsWith("_sort.rs"));
export function parseData(input: string) {
  const parts = input.trim().split(/[,、，\s]+/);
  if (
    parts.length > 24 ||
    !parts.every((s) => /^-?\d+$/.test(s) && Math.abs(Number(s)) <= 9999)
  )
    throw Error("−9999 ～ 9999 の整数を 1 ～ 24 個入力してください");
  return parts.map(Number);
}
export function program(index: number, values: number[]) {
  const source = sorts[index].source;
  const code = source.replace(
    /(let (?:mut arr|data) = (?:vec!)?\[)[^\]]*\]/,
    (_, head) => head + values.join(", ") + "]",
  );
  if (!code.includes("[" + values.join(", ") + "]"))
    throw Error("入力配列を設定できません");
  return code;
}
export function replay(events: Event[]) {
  const history = new History(events);
  const first = events.find((e) => e.kind === "ArrayCreated");
  const initial =
    first?.kind === "ArrayCreated" && Array.isArray(first.value)
      ? first.value
      : ([] as number[]);
  const points = measurements(events);
  points[0] = { ...points[0], step: first?.step ?? 0 };
  const last = history.at(events.length);
  const output =
    last.vars.find((v) => v.name === "sorted")?.value ??
    last.vars.find((v) => v.name === "arr")?.value;
  const reference = [...initial].sort((a, b) => a - b);
  if (
    !Array.isArray(output) ||
    output.length !== initial.length ||
    output.some((v, i) => v !== reference[i])
  )
    throw Error("整列結果を確認できませんでした");
  return { history, points, output, initial };
}
export type Run = ReturnType<typeof replay>;
export function frame(run: Run, index: number) {
  const point = run.points[Math.min(index, run.points.length - 1)];
  const state = run.history.at(point.step),
    event = run.history.events[point.step - 1];
  const done = index >= run.points.length - 1;
  let data: Value | undefined = done ? run.output : undefined;
  let name = done ? "整列済み" : "入力";
  let active: number[] = [];
  if (!done && event) {
    if (event.kind === "FunctionReturned") {
      data = event.result ?? undefined;
      name = "戻り値";
    } else if (event.kind === "FunctionEntered") {
      data = event.args[0]?.[1];
      name = "引数";
    } else {
      const a =
        event.kind === "Comparison" ? (event.left ?? event.right) : undefined;
      const key = a?.name ?? ("name" in event ? event.name : "");
      const local = state.vars.findLast((v) => v.name === key);
      if (local && Array.isArray(local.value)) {
        data = local.value;
        name = key;
        if (event.kind === "Comparison")
          active = [event.left, event.right]
            .filter((v) => v?.name === key)
            .map((v) => v!.index);
        if (event.kind === "ArraySwap") active = [event.left, event.right];
        if (event.kind === "ArrayWrite") active = [event.index];
      }
    }
  }
  return {
    point,
    done,
    data: Array.isArray(data) ? data : run.initial,
    name,
    active,
    event,
  };
}
export type Pair = [Run, Run];
export type Growth = { n: number; values: Measurement[] }[];
export async function evaluatePair(
  indices: number[],
  values: number[],
  alive: () => boolean,
) {
  const runs: Run[] = [];
  // The Tauri worker cancels an earlier request on the next invocation.
  for (const index of indices) {
    if (!alive()) return;
    const result = await execute(program(index, values));
    if (!alive()) return;
    if ("Err" in result) throw Error(result.Err.message);
    runs.push(replay(result.Ok));
  }
  return runs as Pair;
}
export function sizes(n: number) {
  return [
    ...new Set([
      1,
      ...Array.from({ length: 6 }, (_, i) => Math.ceil((n * (i + 1)) / 6)),
    ]),
  ];
}
