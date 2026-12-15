import { execFileSync } from "node:child_process";
import { expect, it } from "vitest";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { incidentCells } from "../src/visualization/adjacency";
import { infer } from "../src/visualization/infer";
import { overlay, preview } from "../src/visualization/model";
import { stops } from "../src/playback/focus";
import { accesses, rows } from "../src/explore/activity";
import { condition, matches, firstHit } from "../src/explore/condition";
import { reason, weighted } from "../src/explore/explain";

const sample = (id) => samples.find((s) => s.file === id + ".rs").source;
function trace(source) {
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: source, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  const h = new History(events),
    spec = infer(source, events).primary;
  return { events, h, spec, last: h.at(events.length).vars };
}
it("頂点の更新をコード行・距離の緩和・停止条件と対応させる", () => {
  const { h, spec, events } = trace(sample("dijkstra"));
  const history = rows(h, { name: "dist", index: 4, scope: 0 }).filter(
    (r) => !r.read,
  );
  expect(history.map((r) => r.change)).toEqual([
    "初期値 -1",
    "-1 → 9",
    "9 → 5",
  ]);
  const e = history.at(-1).event;
  expect(reason(h, e, spec)).toContain("4 + 1 = 5 < 9");
  expect(matches(h, "dist[4] == 5")).toEqual([e.step]);
  expect(rows(h, { line: e.line }).some((r) => r.event === e)).toBe(true);
});
it("伝播元の添字と更新値を DP の解説に表示する", () => {
  const { h, spec, events } = trace(sample("knapsack"));
  const e = events.find(
    (e) => e.kind === "ArrayWrite" && e.name === "dp" && e.index === 11,
  );
  expect(reason(h, e, spec)).toContain("[0][0] = 0 から [1][2] に 3");
  expect(matches(h, "dp[1][2] == 3 && dp[0][0] == 0")).toEqual([e.step]);
});
it("比較の構文、添字の範囲と型を検証する", () => {
  for (const bad of [
    "",
    "a",
    "a = 1",
    "a += 1",
    "a++ == 3",
    "f() == 1",
    "a[3] != 0 ||",
    "x.z > 0",
    "a[b][c][d] == 1",
    "0".repeat(241) + " == 1",
  ])
    expect(() => condition(bad)).toThrow();
  const vars = [
    { name: "a", value: [0, 1, 2, 3], cols: 2 },
    { name: "i", value: 1 },
    { name: "ok", value: true },
  ];
  expect(condition("a[i][0] >= 2 && ok == true || i < -1")(vars)).toBe(true);
  for (const expr of ["ok == 1", "a[0][2] == 2", "a[i] != 1", "missing != 0"])
    expect(condition(expr)(vars)).toBe(false);
});
it("要点の間の条件成立を拾い、成立中は繰り返し停止しない", () => {
  const { h, events } = trace(
    "fn main(){let mut a=[0,0];let mut x=0;for i in 0..2 {x=1;a[i]=x;x=0;}}",
  );
  const hits = matches(h, "x == 1");
  const points = stops(events, { name: "a", mode: "bars", fields: {} });
  expect(hits).toHaveLength(2);
  expect(points).not.toContain(hits[0]);
  expect(firstHit(hits, 0, events.length)).toBe(hits[0]);
  expect(firstHit(hits, hits[0], events.length)).toBe(hits[1]);
  expect(firstHit(hits, hits[1], events.length)).toBeUndefined();
});
it("同名の配列を分離し、巻き戻し時は後のアクセスを数えない", () => {
  const { h, last, events } = trace(
    "fn main(){let mut a=[1,2];let b=a[0];if b>0 {let mut a=[3,4];a[0]=0;}a[1]=b;a.swap(0,1);}",
  );
  const a = last.find((v) => v.name === "a");
  const read = events.find((e) => e.kind === "ArrayRead");
  expect(accesses(h, a, read.step)).toEqual([
    { r: 1, w: 0 },
    { r: 0, w: 0 },
  ]);
  expect(accesses(h, a, events.length)).toEqual([
    { r: 2, w: 1 },
    { r: 1, w: 2 },
  ]);
  expect(
    rows(h, { name: "a", scope: a.scope, index: 0 })
      .filter((r) => !r.read)
      .map((r) => r.change),
  ).toEqual(["初期値 1", "1 → 1"]);
});
it("変数名と式の書き方を変えた緩和を実測値から判定する", () => {
  const { events } = trace(
    "fn main(){let m=[[0,3,5],[0,0,1],[0,0,0]];let mut x=[0,99,99];for j in 1..3 {if x[j]>x[0]+m[0][j] {x[j]=m[0][j]+x[0];}}}",
  );
  expect(weighted(events)).toMatchObject({
    name: "m",
    fields: { distance: "x" },
  });
  expect(
    weighted(
      events.slice(
        0,
        events.findLastIndex((e) => e.kind === "ArrayWrite"),
      ),
    ),
  ).toBeUndefined();
});
it("名前を置き換えた全7例でも、対応する補助変数と要点を選ぶ", () => {
  for (const id of [
    "scc",
    "ford",
    "dinic",
    "lazy",
    "fenwick",
    "z_algorithm",
    "rolling",
  ]) {
    const renamed = sample(id).replace(
      /\b(edges|tree|width|component|total|delta|capacity|residual|path|lazy|order|level|text|hash|pattern|z|hits|start|u|v)\b/g,
      (n) => "renamed_" + n,
    );
    const { spec, h, events } = trace(renamed);
    expect(spec.fields.algorithm, id).toBe(id === "z_algorithm" ? "z" : id);
    expect(spec.name).toMatch(/^renamed_/);
    const moment = preview(events, spec);
    expect(stops(events, spec)).toContain(moment);
    const info = overlay(h.at(moment).vars, spec);
    if (spec.fields.residual) {
      expect(info.path[0]).toBe(0);
      expect(info.path.at(-1)).toBe(4);
      expect(info.total).toBeGreaterThan(0);
      expect(info.residual.length).toBe(25);
    }
  }
}, 30000);
it("最大流の両手法で容量変更を反映し、終了時の残余容量を検証する", () => {
  for (const id of ["dinic", "ford"]) {
    const { spec, last } = trace(
      sample(id).replace("[0, 7, 5, 0, 0]", "[0, 3, 2, 0, 0]"),
    );
    const info = overlay(last, spec);
    expect(info.total).toBe(5);
    expect(info.residual.slice(0, 5)).toEqual([0, 0, 0, 0, 0]);
    expect(info.residual[5] + info.residual[10]).toBe(5);
  }
}, 15000);
it("訪問配列の作成前でも隣接リストの実際の入辺と出辺だけを追う", () => {
  const { h, spec, events } = trace(sample("neighbors"));
  const first = events.find((e) => e.kind === "ArrayCreated");
  const { vars } = h.at(first.step);
  const adj = vars.find((v) => v.name === spec.name);
  expect(vars.some((v) => v.name === spec.fields.seen)).toBe(false);
  const { neighbors } = overlay(vars, spec);
  const cells = (i) => incidentCells(adj.value, adj.cols, neighbors, i);
  expect(cells(4)).toEqual([3, 4, 8]);
  expect(cells(5)).toEqual([6, 8]);
  const history = rows(h, {
    name: adj.name,
    scope: adj.scope,
    indices: cells(4),
  });
  expect(history.filter((r) => r.read).map((r) => r.change)).toEqual([
    "adj[1][1] = 4",
    "adj[2][0] = 4",
    "adj[4][0] = 5",
  ]);
});
it("明示した隣接リストで自己辺・重複・空欄・孤立頂点を区別する", () => {
  const { h, spec, last } = trace(
    "// @viz graph adj neighbors=true\nfn main(){let mut adj=[[0,1,1],[-1,-1,-1],[-1,-1,-1]];adj[0][2]=0;let a=adj[1][0];}",
  );
  expect(spec.origin).toBe("comment");
  const adj = last.find((v) => v.name === "adj");
  const { neighbors } = overlay(last, spec);
  const cells = (i) => incidentCells(adj.value, adj.cols, neighbors, i);
  expect(cells(0)).toEqual([0, 1, 2]);
  expect(cells(1)).toEqual([1]);
  expect(cells(2)).toEqual([]);
  const history = (i) =>
    rows(h, { name: "adj", scope: adj.scope, indices: cells(i) });
  expect(history(0).map((r) => r.change)).toEqual(["初期値 0", "1 → 0"]);
  expect(history(2)).toEqual([]);
  expect(incidentCells([0, 1, 2, 0], 2, false, 1)).toEqual([2, 1, 3]);
});
