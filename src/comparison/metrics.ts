import type { Event } from "../playback/types";

export const labels = {
  comparisons: "配列比較",
  swaps: "交換",
  writes: "配列の更新",
  calls: "呼び出し",
  depth: "深さ",
  peak: "最大深度",
  step: "全履歴",
};
export type Metric = keyof typeof labels;
export type Measurement = Record<Metric, number>;
export const zero: Measurement = {
  step: 0,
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
  for (const e of events) {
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
  "配列比較は配列要素を直接含む比較。配列の更新は書き込み・追加・削除・全体代入。交換は swap の回数。深さと呼び出しは main を除きます。全履歴は行の実行や条件の評価を含むイベント数です。";
