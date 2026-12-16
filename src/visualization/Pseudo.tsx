import { samples } from "../samples";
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
const scripts: Record<string, string[]> = {
  dijkstra: [
    "dist[始点] ← 0",
    "未確定の最短頂点 u を選ぶ",
    "候補 ← dist[u] + 重み(u,v)",
    "if 未到達 または 候補 < dist[v]",
    "距離と前の頂点を更新",
    "終点から経路を復元",
  ],
  quick_sort: [
    "基準値と左右の列を用意",
    "残りの要素を走査",
    "要素 x を取り出す",
    "if x < 基準値",
    "対応する列へ追加",
    "左右を再帰整列して連結",
  ],
  union_find: [
    "parent[i] ← i",
    "各組の根を探す",
    "親をたどる",
    "根と集合サイズを比較",
    "経路圧縮・小さい木を併合",
    "親の配列を出力",
  ],
  insertion: [
    "先頭を整列済みにする",
    "右から次の値を選ぶ",
    "挿入する値を退避",
    "左隣と順序を比較",
    "値をずらして挿入",
    "整列結果を返す",
  ],
  selection: [
    "最小・最大候補 ← 先頭",
    "未整列区間を走査",
    "次の要素を読む",
    "候補より優先するか判定",
    "候補を更新し先頭と交換",
    "整列結果を返す",
  ],
  heap: [
    "空のヒープを用意",
    "上下に移動を繰り返す",
    "親と子の値を読む",
    "ヒープ条件を確認",
    "親子を交換・根を取り出す",
    "取り出し列を返す",
  ],
  tarjan: [
    "発見順と low を用意",
    "未探索の頂点から DFS",
    "隣接先と low を読む",
    "if low[u] = 発見順[u]",
    "low 更新・成分確定",
    "強連結成分を返す",
  ],
  knapsack: [
    "dp[0][容量] ← 0",
    "各品物と残容量を反復",
    "取る場合と取らない場合を読む",
    "候補の価値を比較",
    "最大価値を記録",
    "選んだ品物を復元",
  ],
};
// For unedited examples, follow the actual source region even when a final
// reconstruction loop emits reads, comparisons and writes of its own.
const regions: Record<string, [string, number][]> = {
  dijkstra: [
    ["while open.len()", 1],
    ["for v in", 2],
    ["if dist[v] < 0 ||", 3],
    ["if dist[v] < 0 {", 4],
    ["let mut path", 5],
  ],
  quick_sort: [
    ["for i in 1..a.len()", 1],
    ["if a[i] < pivot", 3],
    ["low.push", 4],
    ["let mut result", 5],
    ["fn main()", 0],
    ["let sorted", 5],
  ],
  union_find: [
    ["for i in 0..pairs", 1],
    ["while x !=", 2],
    ["for k in", 4],
    ["roots.push", 1],
    ["if size", 3],
    ["parent[b] =", 4],
    ["println!", 5],
  ],
  knapsack: [
    ["for i in", 1],
    ["let mut best", 2],
    ["if c >=", 3],
    ["let take", 2],
    ["if take", 3],
    ["best = take", 4],
    ["let width", 5],
  ],
  tarjan: [
    ["for root", 1],
    ["if cursor", 2],
    ["if low[u]==", 3],
    ["count+=", 4],
    ["println!", 5],
  ],
  heap: [
    ["for i in", 1],
    ["heap.push", 4],
    ["let mut pos", 1],
    ["while pos", 3],
    ["let up", 2],
    ["heap.swap(pos, up)", 4],
    ['println!("最大', 1],
    ["heap.swap(0", 4],
    ["let mut done", 1],
    ["let mut child", 2],
    ["if child", 3],
    ["heap.swap(pos, child)", 4],
    ['println!("取り', 5],
  ],
};
const phases = new Map(
  samples.flatMap(({ file, source }) => {
    const rules = regions[file.slice(0, -3)];
    if (!rules) return [];
    let current = 0;
    return [
      [
        file,
        source.split("\n").map((line) => {
          const rule = rules.find(([start]) =>
            line.trimStart().startsWith(start),
          );
          if (rule) current = rule[1];
          return current;
        }),
      ] as const,
    ];
  }),
);
export function samplePhase(file: string, e?: Event) {
  if (!e || e.kind === "ExecutionFinished" || e.kind === "FunctionReturned")
    return phase(e);
  const region = phases.get(file)?.[e.line - 1];
  if (file === "quick_sort.rs" && region === 3 && e.kind === "ArrayRead")
    return 2;
  if (file === "heap.rs" && region === 3 && e.kind === "ArrayRead") return 2;
  return region ?? phase(e);
}
export function Pseudo({
  sample,
  source,
  event,
  binding,
}: {
  sample?: number;
  source?: string;
  event?: Event;
  binding?: Binding;
}) {
  const f = binding?.fields,
    method = f?.method;
  const sampleInfo = sample !== undefined ? samples[sample] : undefined;
  const template =
    scripts[method ?? ""] ??
    scripts[f?.algorithm ?? ""] ??
    (sampleInfo && sampleInfo.source === source
      ? scripts[sampleInfo.file.slice(0, -3)]
      : undefined);
  const parts =
    template ??
    (method === "bfs" || method === "dfs"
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
            ]);
  const current =
    sampleInfo && sampleInfo.source === source
      ? samplePhase(sampleInfo.file, event)
      : phase(event);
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
