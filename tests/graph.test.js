import { it, expect } from "vitest";
import { example, fromCode, search } from "../src/graph/search";
it("同じグラフで辺数と重みの異なる解を訪問ごとに記録", () => {
  const graph = example(),
    b = search(graph, "bfs"),
    d = search(graph, "dijkstra");
  expect(b.at(-1)).toMatchObject({ path: [0, 1, 6], cost: 14 });
  expect(d.at(-1)).toMatchObject({ path: [0, 2, 4, 5, 6], cost: 7 });
  expect(b[1]).toMatchObject({ order: [0], frontier: [1, 2, 3], path: [] });
  expect(search(graph, "dfs").at(-1).order).toEqual([0, 1, 4, 2, 3, 5, 6]);
});
it("有向辺・到達不能・始点と終点が同じ場合", () => {
  const spec = { mode: "graph", name: "adj", fields: { neighbors: "true" } };
  const graph = fromCode(
    [{ kind: "ArrayCreated", name: "adj", value: { data: [1, -1], cols: 1 } }],
    spec,
  );
  for (const a of ["bfs", "dfs", "dijkstra", "astar"]) {
    expect(search(graph, a).at(-1).cost).toBe(1);
    expect(search({ ...graph, start: 1 }, a).at(-1)).toMatchObject({
      cost: 0,
      path: [1],
    });
    expect(search({ ...graph, start: 1, goal: 0 }, a).at(-1)).toMatchObject({
      done: true,
      path: [],
      cost: undefined,
    });
  }
  expect(() =>
    fromCode(
      [
        {
          kind: "ArrayCreated",
          name: "adj",
          value: { data: [0, -1, 0, 0], cols: 2 },
        },
      ],
      { ...spec, fields: {} },
    ),
  ).toThrow();
});
it("配置や辺が異なる有向グラフの A* とダイクストラ法を全点対最短距離と照合", () => {
  let seed = 1024;
  function draw(k) {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed % k;
  }
  for (let trial = 0; trial < 50; trial++) {
    const n = 7,
      points = Array.from({ length: n }, () => ({
        x: draw(400),
        y: draw(200),
      }));
    const weights = Array.from({ length: n * n }, (_, i) =>
      i % (n + 1) && draw(3) === 0 ? draw(99) + 1 : 0,
    );
    const d = weights.map((w, i) => (i % (n + 1) ? w || Infinity : 0));
    for (let k = 0; k < n; k++)
      for (let i = 0; i < n; i++)
        for (let j = 0; j < n; j++)
          d[i * n + j] = Math.min(d[i * n + j], d[i * n + k] + d[k * n + j]);
    for (let start = 0; start < n; start++)
      for (const algorithm of ["astar", "dijkstra"]) {
        const goal = (start + 3) % n;
        const frame = search({ points, weights, start, goal }, algorithm).at(
          -1,
        );
        expect(frame.cost ?? Infinity).toBe(d[start * n + goal]);
        expect(new Set(frame.order).size).toBe(frame.order.length);
      }
  }
});
