import type { Event } from "../playback/types";
import type { Binding } from "./model";
export function phase(e?: Event) {
  switch (e?.kind) {
    case "ExecutionFinished":
    case "FunctionReturned":
    case "Output":
      return 5;
    case "ArrayWrite":
    case "ArraySwap":
    case "VariableChanged":
      return 4;
    case "ConditionEvaluated":
    case "Comparison":
      return 3;
    case "ArrayRead":
    case "ArrayRemove":
      return 2;
    case "LoopStarted":
    case "LoopIteration":
    case "LineExecuted":
    case "ScopeExited":
      return 1;
    default:
      return 0;
  }
}
export function Pseudo({
  event,
  binding,
}: {
  event?: Event;
  binding?: Binding;
}) {
  const f = binding?.fields,
    method = f?.method;
  const parts =
    method === "bfs" || method === "dfs"
      ? [
          "候補 ← [始点]",
          "while 候補が空でない",
          method === "bfs"
            ? "u ← 先頭、隣接先 v を読む"
            : "u ← 末尾、隣接先 v を読む",
          "if 隣接かつ未訪問",
          "訪問を記録、候補に v を追加",
          "結果を返す",
        ]
      : method === "backward" ||
          method === "dp" ||
          method === "twoBack" ||
          method === "scan" ||
          f?.algorithm?.includes("dp")
        ? [
            "dp[始点] ← 初期値",
            "for 各状態 i",
            "遷移元を読む",
            "候補を比較",
            "dp[i] ← 遷移結果",
            "答えを出力",
          ]
        : method === "bubble"
          ? [
              "A ← 入力配列",
              "for 未整列区間の各 j",
              "a, b ← A[j], A[j + 1]",
              "if a と b が逆順",
              "swap(A[j], A[j + 1])",
              "return A",
            ]
          : [
              "変数・引数を用意",
              "次の処理へ",
              "値を取り出す",
              "条件を判定",
              "値を更新",
              "結果を返す",
            ];
  const current = phase(event);
  return (
    <details className="pseudocode">
      <summary>
        疑似コード　{event?.line ?? 1} 行　•　{parts[current]}
      </summary>
      <ol>
        {parts.map((p, i) => (
          <li key={i} aria-current={i === current ? "step" : undefined}>
            {i + 1}　{p}
          </li>
        ))}
      </ol>
    </details>
  );
}
