import type { Point } from "../visualization/graphLayout";
import { positions, edgesFor, graphLayout } from "../visualization/graphLayout";
import { matrixFrom } from "../visualization/adjacency";
import type { Binding } from "../visualization/model";
import type { Event } from "../playback/types";
export type Graph = {
  points: Point[];
  weights: number[];
  start: number;
  goal: number;
};
export const limit = 12;
export const algorithms = {
  bfs: "幅優先探索  BFS",
  dfs: "深さ優先探索  DFS",
  dijkstra: "ダイクストラ法",
  astar: "A* 探索",
  bellman: "Bellman-Ford 法",
  zeroOne: "0-1 BFS",
  bidirectional: "双方向 BFS（辺数）",
};
export type Algorithm = keyof typeof algorithms;
export function example(): Graph {
  const points = [
    [39, 135],
    [231, 43],
    [135, 146],
    [120, 230],
    [250, 170],
    [368, 143],
    [461, 96],
  ].map(([x, y]) => ({ x, y }));
  const weights = Array(49).fill(0);
  for (const [a, b, w] of [
    [0, 1, 6],
    [1, 6, 8],
    [0, 2, 2],
    [0, 3, 3],
    [2, 3, 2],
    [2, 4, 2],
    [1, 4, 5],
    [4, 5, 2],
    [5, 6, 1],
    [3, 4, 4],
    [1, 5, 6],
  ])
    weights[a * 7 + b] = weights[b * 7 + a] = w;
  return { points, weights, start: 0, goal: 6 };
}
export function fromCode(events: Event[], spec?: Binding): Graph {
  const e = events.find(
    (e) => e.kind === "ArrayCreated" && e.name === spec?.name,
  );
  if (
    spec?.mode !== "graph" ||
    e?.kind !== "ArrayCreated" ||
    Array.isArray(e.value)
  )
    throw Error("グラフと判定されたコードを実行してから読み込んでください");
  const weights = matrixFrom(
    e.value.data,
    e.value.cols,
    spec.fields.neighbors === "true",
  );
  if (!weights || !weights.length || weights.length > limit ** 2)
    throw Error("1～12 頂点の隣接行列か隣接リストを指定してください");
  const n = Math.sqrt(weights.length);
  if (
    weights.some(
      (w, i) =>
        !Number.isInteger(w) || w < 0 || w > 99 || (i % (n + 1) === 0 && w),
    )
  )
    throw Error("自己ループなし、辺の重み 1～99 のグラフを使用してください");
  const layout = graphLayout(n, edgesFor(weights, false, n));
  const scaled = layout.points.map((p) => ({
    x: (500 * p.x) / layout.width,
    y: (270 * p.y) / layout.height,
  }));
  const crowded = scaled.some((p, i) =>
    scaled.some((q, j) => i !== j && Math.hypot(p.x - q.x, p.y - q.y) < 60),
  );
  return {
    weights: [...weights],
    points: crowded ? positions(n, false, 500, 270) : scaled,
    start: 0,
    goal: n - 1,
  };
}
export type Frame = {
  order: number[];
  frontier: number[];
  path: number[];
  cost?: number;
  done: boolean;
  parent: number[];
};
function estimates({ points, weights, goal }: Graph, binary: boolean) {
  const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
  // Every edge pays at least this much per unit of straight-line distance.
  let scale = Infinity;
  const n = points.length;
  weights.forEach((w, i) => {
    if (w)
      scale = Math.min(
        scale,
        edgeCost(w, binary) /
          distance(points[Math.floor(i / n)], points[i % n]),
      );
  });
  return points.map((p) =>
    Number.isFinite(scale) ? Math.floor(distance(p, points[goal]) * scale) : 0,
  );
}
// Matrix zero denotes an absent edge, even in binary cost mode.
export const edgeCost = (w: number, binary: boolean) =>
  binary ? Number(w > 1) : w;
export function search(
  graph: Graph,
  algorithm: Algorithm,
  binary = algorithm === "zeroOne",
): Frame[] {
  const { start, goal, weights, points } = graph,
    n = points.length;
  const h =
    algorithm === "astar" ? estimates(graph, binary) : points.map(() => 0);
  const weighted = algorithm === "astar" || algorithm === "dijkstra",
    dfs = algorithm === "dfs";
  const dist = points.map(() => Infinity),
    parent = points.map(() => -1),
    order: number[] = [],
    path: number[] = [];
  const frontier = [start],
    frames: Frame[] = [];
  dist[start] = 0;
  function record(done: boolean) {
    frames.push({
      order: [...order],
      frontier: [...frontier],
      path: [...path],
      parent: [...parent],
      done,
      cost: path.length ? dist[goal] : undefined,
    });
  }
  function finish() {
    frontier.length = 0;
    if (Number.isFinite(dist[goal])) {
      for (let v = goal; v !== -1; v = parent[v]) path.unshift(v);
    }
    record(true);
    return frames;
  }
  if (algorithm === "zeroOne" && !binary)
    throw Error("0-1 BFS には二値の重みを使ってください");
  if (algorithm === "bellman") {
    if (weights.some((w) => w < 0))
      throw Error("比較画面では負の辺は扱えません");
    record(false);
    for (let pass = 1; pass < n; pass++) {
      frontier.length = 0;
      for (let u = 0; u < n; u++) {
        if (!Number.isFinite(dist[u])) continue;
        order.push(u);
        for (let v = 0; v < n; v++) {
          const w = weights[u * n + v],
            d = dist[u] + edgeCost(w, binary);
          if (!w || dist[v] <= d) continue;
          dist[v] = d;
          parent[v] = u;
          if (!frontier.includes(v)) frontier.push(v);
        }
        record(false);
      }
      if (!frontier.length) break;
    }
    return finish();
  }
  if (algorithm === "bidirectional") {
    const queues = [[start], [goal]],
      depth = [points.map(() => Infinity), points.map(() => Infinity)],
      next = points.map(() => -1);
    depth[0][start] = depth[1][goal] = 0;
    let best = Infinity,
      meeting = -1;
    frontier.push(goal);
    record(false);
    for (let side = 0; queues.every((q) => q.length); side = 1 - side) {
      const q = queues[side];
      const u = q.shift()!;
      order.push(u);
      for (let v = 0; v < n; v++) {
        if (
          !weights[side ? v * n + u : u * n + v] ||
          depth[side][v] !== Infinity
        )
          continue;
        depth[side][v] = depth[side][u] + 1;
        (side ? next : parent)[v] = u;
        q.push(v);
      }
      for (let v = 0; v < n; v++) {
        const length = depth[0][v] + depth[1][v];
        if (length < best) {
          best = length;
          meeting = v;
        }
      }
      frontier.splice(0, frontier.length, ...new Set(queues.flat()));
      record(false);
      if (
        !queues[0].length ||
        !queues[1].length ||
        best <= depth[0][queues[0][0]] + depth[1][queues[1][0]]
      )
        break;
    }
    if (meeting !== -1) {
      for (let v = meeting; next[v] !== -1; v = next[v]) parent[next[v]] = v;
      dist[goal] = 0;
      for (let v = goal; parent[v] !== -1; v = parent[v])
        dist[goal] += edgeCost(weights[parent[v] * n + v], binary);
    }
    return finish();
  }
  record(false);
  while (frontier.length) {
    const u = frontier.shift()!;
    order.push(u);
    if (u === goal) {
      for (let id = goal; id !== -1; id = parent[id]) path.unshift(id);
      record(true);
      break;
    }
    for (let i = 0; i < n; i++) {
      const v = dfs ? n - 1 - i : i,
        w = weights[u * n + v];
      if (!w || order.includes(v)) continue;
      const pending = frontier.indexOf(v);
      if (algorithm === "zeroOne") {
        const c = edgeCost(w, true);
        if (dist[v] <= dist[u] + c) continue;
        if (pending >= 0) frontier.splice(pending, 1);
        if (c) frontier.push(v);
        else frontier.unshift(v);
      } else if (dfs) {
        // Promote the deeper branch to match recursive DFS, even if already queued.
        if (pending >= 0) frontier.splice(pending, 1);
        frontier.unshift(v);
      } else {
        if (
          pending >= 0 &&
          (!weighted || dist[v] <= dist[u] + edgeCost(w, binary))
        )
          continue;
        if (pending < 0) frontier.push(v);
      }
      parent[v] = u;
      dist[v] = dist[u] + edgeCost(w, binary);
    }
    if (weighted)
      frontier.sort(
        (a, b) => dist[a] + h[a] - (dist[b] + h[b]) || h[a] - h[b] || a - b,
      );
    record(frontier.length === 0);
  }
  return frames;
}
