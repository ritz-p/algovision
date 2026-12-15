import { apply, initial } from "../playback/history";
import type { Event } from "../playback/types";

export const labels = {
  comparisons: "配列比較",
  swaps: "交換",
  writes: "配列の更新",
  calls: "呼び出し",
  depth: "深さ",
  peak: "最大深度",
  step: "全履歴",
  iterations: "反復",
  space: "空間",
};
export type Metric = keyof typeof labels;
export type Measurement = Record<Metric, number>;
export const zero: Measurement = {
  step: 0,
  iterations: 0,
  space: 0,
  comparisons: 0,
  swaps: 0,
  writes: 0,
  calls: 0,
  depth: 0,
  peak: 0,
};
export function measurements(events: Event[], detailed = false) {
  const result = [zero];
  const m = { ...zero };
  const state = initial();
  const slots = (vars: typeof state.vars) =>
    vars.reduce(
      (n, v) => n + (Array.isArray(v.value) ? 1 + v.value.length : 1),
      0,
    );
  const callers: number[] = [];
  let saved = 0;
  for (const e of events) {
    if (e.kind === "FunctionEntered") {
      const live = slots(state.vars);
      callers.push(live);
      saved += live;
    }
    if (e.kind === "FunctionReturned") saved -= callers.pop() ?? 0;
    apply(state, e);
    if (
      [
        "FunctionEntered",
        "ArrayCreated",
        "VariableDeclared",
        "ArrayWrite",
        "VariableChanged",
      ].includes(e.kind)
    )
      m.space = Math.max(m.space, saved + slots(state.vars) + callers.length);
    if (e.kind === "LoopIteration") m.iterations++;
    switch (e.kind) {
      case "FunctionEntered":
        m.calls++;
        m.depth++;
        m.peak = Math.max(m.depth, m.peak);
        break;
      case "FunctionReturned":
        m.depth--;
        break;
      case "Comparison":
        if (!e.left && !e.right) continue;
        m.comparisons++;
        break;
      case "ArraySwap":
        m.swaps++;
        break;
      case "ArrayRead":
        if (detailed) break;
        continue;
      case "VariableChanged":
        if (!Array.isArray(e.value)) {
          if (detailed) break;
          continue;
        }
        m.writes++;
        break;
      case "ArrayRemove":
      case "ArrayWrite":
        m.writes++;
        break;
      case "ExecutionFinished":
        break;
      default:
        continue;
    }
    result.push({ ...m, step: e.step });
  }
  return result;
}
export function atStep(series: Measurement[], step: number) {
  let lo = 0,
    hi = series.length;
  while (lo + 1 < hi) {
    const m = (lo + hi) >> 1;
    if (series[m].step <= step) lo = m;
    else hi = m;
  }
  return lo;
}
export const metricHelp =
  "配列比較は配列要素を直接含む比較。配列の更新は書き込み・追加・削除・全体代入。交換は swap の回数。深さと呼び出しは main を除きます。全履歴は行の実行や条件の評価を含むイベント数です。反復はループ本体の実行回数、空間は生存変数・配列要素・呼び出し枠の合計の最大値。";
export function profile(events: Event[]) {
  const peak = measurements(events).at(-1)!;
  const loops = new Map<
    string,
    { line: number; depth: number; step: number; count: number }
  >();
  for (const e of events) {
    const key = e.line + "/" + e.column;
    if (e.kind === "LoopStarted" && !loops.has(key))
      loops.set(key, { line: e.line, depth: e.depth, step: e.step, count: 0 });
    const loop = loops.get(key);
    if (loop && e.kind === "LoopIteration") loop.count++;
  }
  return { peak, loops: [...loops.values()].sort((a, b) => b.count - a.count) };
}
