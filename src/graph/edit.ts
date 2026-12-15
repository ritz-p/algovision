import type { Point } from "../visualization/graphLayout";
import { limit, type Graph } from "./search";

export function place(g: Graph, p: Point, index = g.points.length): Graph {
  const n = g.points.length;
  if (index === n && n >= limit) throw Error("頂点は 12 個まで追加できます");
  const pos = {
    x: Math.max(22, Math.min(478, p.x)),
    y: Math.max(22, Math.min(248, p.y)),
  };
  if (
    g.points.some(
      (q, i) => i !== index && Math.hypot(q.x - pos.x, q.y - pos.y) < 48,
    )
  )
    throw Error("別の頂点から少し離してください");
  const points = [...g.points];
  points[index] = pos;
  if (index !== n) return { ...g, points };
  const weights = Array.from({ length: (n + 1) ** 2 }, (_, i) => {
    const a = Math.floor(i / (n + 1)),
      b = i % (n + 1);
    return a === n || b === n ? 0 : g.weights[a * n + b];
  });
  return { ...g, points, weights };
}
export function removeVertex(g: Graph, v: number): Graph {
  const n = g.points.length;
  if (n === 1) throw Error("頂点は 1 個以上必要です");
  const remap = (i: number, fallback: number) =>
    i === v ? fallback : i > v ? i - 1 : i;
  return {
    points: g.points.filter((_, i) => i !== v),
    weights: g.weights.filter((_, i) => Math.floor(i / n) !== v && i % n !== v),
    start: remap(g.start, 0),
    goal: remap(g.goal, n - 2),
  };
}
export function connect(
  g: Graph,
  a: number,
  b: number,
  directed: boolean,
  weight: number | null,
): Graph {
  const n = g.points.length;
  if (a === b) throw Error("異なる頂点を選んでください");
  if (
    weight !== null &&
    (!Number.isInteger(weight) || weight < 1 || weight > 99)
  )
    throw Error("重みは 1～99 の整数で指定してください");
  const weights = [...g.weights];
  weights[a * n + b] = weight ?? 0;
  if (!directed) weights[b * n + a] = weight ?? 0;
  return { ...g, weights };
}
