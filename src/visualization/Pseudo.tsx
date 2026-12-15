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
          "待機列・訪問状態を用意",
          "候補を反復",
          method === "bfs" ? "先頭・隣接先を読む" : "末尾・隣接先を読む",
          "探索条件を判定",
          "訪問状態・待機列を更新",
          "結果を返す",
        ]
      : method === "backward" ||
          method === "dp" ||
          method === "twoBack" ||
          method === "scan" ||
          f?.algorithm?.includes("dp")
        ? [
            "初期状態を置く",
            "次の状態へ",
            "遷移元を読む",
            "候補を比較",
            "状態を更新",
            "答えを出力",
          ]
        : method === "bubble"
          ? [
              "配列を用意",
              "走査を繰り返す",
              "隣り合う値を読む",
              "大小を比較",
              "順序が逆なら交換",
              "整列結果を返す",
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
