import { samples } from "../samples";
import { literal } from "../editor/literals";
import type { Graph } from "../graph/search";

export function generate(g: Graph, tree: boolean) {
  const n = g.points.length,
    a = g.weights;
  if (n < 2 || n > 12 || n * n !== a.length)
    throw Error("頂点を 2 ～ 12 個置いてください");
  const source = samples.find(
    (s) => s.file === (tree ? "distances.rs" : "dijkstra.rs"),
  )!.source;
  if (!tree) {
    const rows = g.points.map((_, i) =>
      JSON.stringify(a.slice(i * n, i * n + n)),
    );
    return literal(source, "edges", true).replace(
      "[\n        " + rows.join(",\n        ") + "\n    ]",
    );
  }
  const parent = [-1],
    order = [0];
  let edges = 0;
  for (let i = 0; i < n; i++)
    for (let j = 0; j < i; j++) {
      if (a[i * n + j] !== a[j * n + i] || a[i * n + j] > 1)
        throw Error("木には重み 1 の無向辺を使ってください");
      if (a[i * n + j]) edges++;
    }
  for (let i = 0; i < order.length; i++)
    for (let v = 0; v < n; v++) {
      if (!a[order[i] * n + v] || order.includes(v)) continue;
      order.push(v);
      parent.push(i);
    }
  if (order.length !== n) throw Error("頂点 0 から届かない頂点があります");
  if (edges !== n - 1)
    throw Error("閉路があります。余分な辺を削除してください");
  return (
    "// 根 0 から幅優先順に振り直した頂点の元の番号 " +
    JSON.stringify(order) +
    "\n" +
    literal(source, "parent").replace(JSON.stringify(parent))
  );
}
