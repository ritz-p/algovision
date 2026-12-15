import { execFileSync } from "node:child_process";
import { it, expect } from "vitest";
import { samples } from "../src/samples";
import { infer } from "../src/visualization/infer";
import { transition } from "../src/explore/transition";
import { weighted } from "../src/explore/explain";
import { arc } from "../src/visualization/motion";
import { preview } from "../src/visualization/model";
import { profile } from "../src/comparison/metrics";
import { exampleCapacity, flowSource, augmentations } from "../src/graph/flow";
import { stops } from "../src/playback/focus";
const sample = (id) => samples.find((x) => x.file === id + ".rs").source;
function trace(input) {
  return JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 },
    ),
  );
}
function output(source) {
  return trace(source)
    .filter((e) => e.kind === "Output")
    .at(-1).text;
}
it("主関数と補助関数で同名の変数を混同せず探索を判定する", () => {
  const helper = sample("bfs")
    .replace("fn main", "fn visit")
    .replaceAll("edges", "links");
  const src = helper + "\nfn main(){let links=[1,2];visit();}";
  const views = infer(src, trace(src));
  expect(views.frames.get("main").byName.has("links")).toBe(false);
  expect(views.frames.get("visit").byName.get("links").fields.method).toBe(
    "bfs",
  );
});
it("関数の引数と戻り値を通る辺の緩和をたどる", () => {
  const src =
    "fn add(x:i32,y:i32)->i32{x+y} fn main(){let m=[[0,3,5],[0,0,1],[0,0,0]];let mut x=[0,99,99];for j in 1..3 {let alt=add(x[0],m[0][j]);if x[j]>alt {x[j]=alt;}}}";
  expect(weighted(trace(src))).toMatchObject({
    name: "m",
    fields: { distance: "x" },
  });
});
it("処理の根拠に基づき BFS・DFS・ダイクストラ法・A*・DP を区別する", () => {
  for (const [id, method] of Object.entries({
    bfs: "bfs",
    neighbors: "bfs",
    dfs: "dfs",
    dijkstra: "dijkstra",
    astar: "astar",
    knapsack: "dp",
    lcs: "dp",
    floyd: "dp",
  })) {
    const src = sample(id),
      b = infer(src, trace(src)).primary;
    expect(b.fields.method, id).toBe(method);
    expect(b.reason.length).toBeGreaterThan(5);
  }
  const plain = "fn main(){let a=[[1,2],[3,4]];let v=a[0][1];}";
  expect(infer(plain, trace(plain)).primary.fields.method).toBeUndefined();
}, 30000);
it("行列の転置、行の交換、セルの連鎖コピーは通常の表として扱う", () => {
  for (const body of [
    "let t=a[0][1]; a[0][1]=a[1][0]; a[1][0]=t;",
    "for j in 0..3 {let t=a[0][j]; a[0][j]=a[1][j]; a[1][j]=t;}",
    "for j in 1..3 {a[0][j]=a[0][j-1];}",
    "a[0][0]=a[0][1]+1; a[1][0]=a[1][1];",
    "for j in 0..3 {a[1][j]=a[0][j]+1;}",
  ]) {
    const src = "fn main(){let mut a=[[1,2,3],[4,5,6],[7,8,9]];" + body + "}";
    const view = infer(src, trace(src)).primary;
    expect(view.mode, body).toBe("grid");
    expect(view.fields.method, body).toBeUndefined();
  }
});
it("直接代入、一時変数、同点を含む最大値選択の漸化式を認識する", () => {
  for (const body of [
    "a[0][j]=a[0][j-1]+1;",
    "let prev=a[0][j-1]; let x=prev+1; a[0][j]=x;",
    "let mut best=a[0][j-1]; let v=a[1][j]; if v>best {best=v;} a[0][j]=best;",
  ]) {
    const src =
      "fn main(){let mut a=[[1,0,0],[0,1,0]]; for j in 1..3 {" + body + "}}";
    expect(infer(src, trace(src)).primary.fields.method, body).toBe("dp");
  }
});
it("ナップサックの採用・棄却・未評価と同点を区別する", () => {
  const events = trace(sample("knapsack"));
  const choice = (i) =>
    transition(
      events,
      events.find(
        (e) => e.kind === "ArrayWrite" && e.index === i && e.name === "dp",
      ),
      9,
    );
  expect(choice(10)).toBeUndefined();
  expect(choice(11).decision).toBe(0);
  expect(choice(11).pair.map((t) => t.formula)).toEqual([
    "[0][0] + value[0] = 0 + 3 = 3",
    "[0][2] = 0",
  ]);
  const decisions = events
    .filter((e) => e.kind === "ArrayWrite" && e.name === "dp")
    .map((e) => transition(events, e, 9))
    .filter(Boolean);
  expect(
    decisions.some(
      (c) => c.decision === 1 && c.pair[0].value < c.pair[1].value,
    ),
  ).toBe(true);
  const ties = trace(
    sample("knapsack").replace("[3, 4, 5, 8]", "[0, 0, 0, 0]"),
  );
  expect(
    transition(
      ties,
      ties.find((e) => e.kind === "ArrayWrite" && e.index === 11),
      9,
    ).decision,
  ).toBe(1);
});
it("ループの深さと反復数、同時に生存する配列と呼び出し枠を数える", () => {
  const p = profile(
    trace(
      "fn f(x:i32){let b=vec![0;x];} fn main(){let a=[0,1];for i in 0..2 {for j in 0..3 {f(4);}}}",
    ),
  );
  expect(p.loops.map((l) => [l.depth, l.count])).toEqual([
    [2, 6],
    [1, 2],
  ]);
  expect(p.peak).toMatchObject({ iterations: 8, space: 12, calls: 6, peak: 1 });
});
it("弧の両端は正確な位置になり、入れ替わる点が重ならない", () => {
  const a = { x: 0, y: 0 },
    b = { x: 60, y: 50 };
  expect(arc(a, b, 0)).toEqual(a);
  expect(arc(a, b, 1)).toEqual(b);
  expect(arc(a, b, 0.5)).not.toEqual(arc(b, a, 0.5));
});
it("最大流は増加路の本数で進め、始終点と到達不能を反映する", () => {
  for (const id of ["ford", "dinic"]) {
    const run = (g) => {
      const s = flowSource(id, g);
      return augmentations(s, trace(s));
    };
    const f = run(exampleCapacity());
    expect(f.length).toBe(id === "ford" ? 9 : 5);
    expect(f[0].total).toBe(0);
    expect(f.at(-1).total).toBe(12);
    for (let i = 1; i < f.length; i++)
      expect(f[i].total - f[i - 1].total).toBe(f[i].delta);
    const g = { start: 2, goal: 1, weights: [0, 3, 0, 0, 0, 0, 4, 1, 0] };
    expect(run(g).at(-1).total).toBe(4);
    expect(run({ ...g, start: 1, goal: 2 })).toHaveLength(1);
    expect(() => flowSource(id, { ...g, start: 1 })).toThrow();
  }
}, 30000);
it("新しい 10 例は改名しても専用表示と要点を選び、実際の出力を保つ", () => {
  const expected = {
    mincost: "流量 3　費用 13",
    matching: "マッチング数 4　相手 [1, 0, 3, 2]",
    lca: "最近共通祖先 = 0",
    bitdp: "最小費用 = 13",
    hull: "凸包の頂点 = [0, 2, 7, 8, 4, 1]",
    intersection: "交差 = true",
    closest: "最近点対 4 と 5　距離の二乗 2",
    manacher: "開始 0　最長回文の長さ 9",
    suffix: "接尾辞配列 = [5, 3, 1, 0, 4, 2]",
    aho: "一致数 = 9",
  };
  for (const [id, want] of Object.entries(expected)) {
    const src = sample(id).replace(
      /\b(capacity|cost|edges|up|parent|pts|mask|dp|text|seq|radius|sa|output|next|fail|hits|state|a|b|v|u)\b/g,
      (s) => "x_" + s,
    );
    const e = trace(src),
      spec = infer(src, e).primary;
    expect(spec.fields.algorithm, id).toBe(id);
    expect(spec.name, id).toMatch(/^x_/);
    expect(stops(e, spec), id).toContain(preview(e, spec));
    expect(e.filter((x) => x.kind === "Output").at(-1).text, id).toBe(want);
    if (id === "lca") expect(spec.fields.b).toBe("x_b");
    if (id === "aho") expect(spec.fields.state).toBe("x_state");
  }
}, 30000);
it("交差の端点と同一直線、重複点、一直線の凸包を扱う", () => {
  const intersect = (pts) =>
    output(
      sample("intersection").replace(
        "[[0,1],[7,5],[1,6],[6,0]]",
        JSON.stringify(pts),
      ),
    );
  expect(
    intersect([
      [0, 0],
      [2, 0],
      [2, 0],
      [4, 0],
    ]),
  ).toBe("交差 = true");
  expect(
    intersect([
      [0, 0],
      [2, 0],
      [3, 0],
      [4, 0],
    ]),
  ).toBe("交差 = false");
  expect(output(sample("closest").replace("[9,0]", "[0,1]"))).toContain(
    "二乗 0",
  );
  expect(
    output(
      sample("hull").replace(/let pts = .*;/, "let pts = [[0,0],[1,1],[2,2]];"),
    ),
  ).toContain("[0, 2]");
}, 15000);
it("入力が異なると最小費用と共通祖先、回文長も変わる", () => {
  expect(output(sample("mincost").replace("demand = 3", "demand = 1"))).toBe(
    "流量 1　費用 3",
  );
  expect(output(sample("lca").replace("b = 5", "b = 7"))).toBe(
    "最近共通祖先 = 3",
  );
  expect(
    output(
      sample("manacher").replace(/let text = .*;/, "let text = [1,2,2,1];"),
    ),
  ).toContain("長さ 4");
  expect(
    output(
      sample("bitdp").replace(/let cost = .*;/, "let cost = [[4,1],[2,9]];"),
    ),
  ).toBe("最小費用 = 3");
}, 15000);
it("距離の加算を別関数にしても候補選択と緩和から識別する", () => {
  const src =
    "fn add(x:i32,y:i32)->i32{x+y}\n" +
    sample("dijkstra").replace("dist[u] + cost", "add(dist[u],cost)");
  const view = infer(src, trace(src)).primary;
  expect(view.fields).toMatchObject({
    distance: "dist",
    method: "dijkstra",
    frontier: "open",
  });
});
