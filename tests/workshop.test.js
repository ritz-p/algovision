import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samplePhase } from "../src/visualization/Pseudo";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { generate } from "../src/studio/generate";
import { estimate } from "../src/comparison/estimate";
import { apply, initial } from "../src/playback/history";
import { transition } from "../src/explore/transition";
const source = (id) => samples.find((s) => s.file === id + ".rs").source;
function recorded(input) {
  return JSON.parse(
    execFileSync(
      "cargo",
      [
        "run",
        "-q",
        "-p",
        "rust-engine",
        "--example",
        "trace",
        "--",
        "--recorded",
      ],
      { input, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
    ),
  );
}
function run(input) {
  const data = recorded(input);
  if (data.Err) throw Error(data.Err.message);
  const h = new History(data.Ok);
  const vars = h.at(data.Ok.length).vars;
  return {
    h,
    get: (k) => vars.find((v) => v.name === k)?.value,
    output: data.Ok.findLast((e) => e.kind === "Output")?.text,
  };
}

it("18 件の出力と実行履歴の役割を照合する", () => {
  const results = {
    tarjan: "成分 3 / [3, 3, 3, 2, 2, 1]",
    dominators: "[-1, 0, 0, 0, 3, 3]",
    blossom: "最大マッチング 3 / 縮約 1",
    sqrtblocks: "[28, 34]",
    mo: "[4, 3, 2, 3]",
    kth: "順位の値 2",
    distances: "[11, 12, 12, 17, 17, 15, 20]",
    probability: "512/1024",
    expected: "626/128",
    runs: "周期 [1, 2, 2]",
    lyndon: "[0, 1, 3, 5, 8, 9]",
    rotation: "開始 5",
    determinant: "行列式 -21",
    generalcrt: "解 10 / 周期 72",
    minimax: "評価 5",
    calipers: "直径の二乗 58",
    halfplanes: "頂点数 5",
    inside: "[1, 0, 2, 0, 2]",
  };
  for (const [id, out] of Object.entries(results)) {
    const code = source(id),
      { h, output } = run(code);
    expect(output, id).toContain(out);
    expect(infer(code, h.events).primary.fields.atlas, id).toBe(id);
  }
}, 60000);
it("矛盾、特異行列、同値の回転、区間境界に対応する", () => {
  expect(run(source("generalcrt").replace("[4,2,1]", "[4,3,1]")).output).toBe(
    "解なし",
  );
  expect(
    run(source("determinant").replace("[3,1,2]", "[0,2,1]")).get("det"),
  ).toBe(0);
  expect(
    run(source("rotation").replace("[2,1,3,1,3,1]", "[2,1,2,1]")).get("result"),
  ).toEqual([1, 2, 1, 2]);
  expect(run(source("kth").replace("k=3", "k=5")).get("lo")).toBe(6);
  expect(
    run(source("expected").replace("distance=7", "distance=1")).output,
  ).toBe("期待手数 2/2");
  expect(
    run(source("probability").replace("threshold=3", "threshold=0")).output,
  ).toBe("成功確率 1024/1024");
}, 20000);
it("奇閉路が複数ある場合も独立な全探索と一致する", () => {
  let seed = 7;
  for (let trial = 0; trial < 10; trial++) {
    const n = (trial % 4) + 4,
      m = Array.from({ length: n }, () => Array(n).fill(0));
    for (let i = 0; i < n; i++)
      for (let j = 0; j < i; j++) {
        seed = (seed * 1664525 + 1013904223) >>> 0;
        m[i][j] = m[j][i] = seed >>> 31;
      }
    function match(v) {
      if (v.length < 2) return 0;
      const [u, ...rest] = v;
      return Math.max(
        match(rest),
        ...rest
          .filter((i) => m[u][i])
          .map((i) => 1 + match(rest.filter((x) => x !== i))),
      );
    }
    const code = source("blossom").replace(
      /let edges=.*;/,
      "let edges=" + JSON.stringify(m) + ";",
    );
    const { get } = run(code);
    expect(get("size")).toBe(match(m.map((_, i) => i)));
    const mate = get("mate");
    mate.forEach((v, i) => {
      if (v >= 0) {
        expect(mate[v]).toBe(i);
        expect(m[i][v]).toBe(1);
      }
    });
  }
}, 30000);
it("関数が返した頂点からの探索を配列名に依存せず判定する", () => {
  const code = `fn forward(x:i32)->i32{x} fn main(){
let roads=[[0,1,1],[0,0,1],[0,0,0]];
let mut todo=vec![0];
let mut mark=vec![1,0,0];
while todo.len()>0{
let tmp=todo.remove(0);let a=forward(tmp);
for b in 0..3{if roads[a][b]==1 && mark[b]==0{mark[b]=1;todo.push(b);}}
}
}`;
  for (const [method, src] of [
    ["bfs", code],
    ["dfs", code.replace("remove(0)", "remove(todo.len()-1)")],
  ]) {
    const events = run(src).h.events.map((e) => ({ ...e, hint: undefined }));
    expect(infer(src, events).primary?.fields.method).toBe(method);
  }
});
it("while と比較関数を使った選択ソートを区別", () => {
  const src =
    "fn lt(x:i32,y:i32)->bool{x<y} fn main(){let mut z=[5,4,3,2,1];let mut i=0;while i<4{let mut k=i;let mut j=i+1;while j<5{if lt(z[j],z[k]) {k=j;}j+=1;}z.swap(i,k);i+=1;}}";
  const method = (code) =>
    infer(code, run(code).h.events).primary?.fields.method;
  expect(method(src)).toBe("selection");
  expect(
    method(
      src
        .replace("lt(z[j],z[k])", "z[j]<z[k]")
        .replace("z.swap(i,k);", "if i!=k { z.swap(i,k); }"),
    ),
  ).toBe("selection");
  expect(method(src.replace("j<5", "j<4"))).not.toBe("selection");
});
it("再帰の呼び出しごとに反転を検出する", () => {
  const src =
    "fn f(n:i32){let mut a=[1,2,3,4];if n>0{a.swap(0,3);f(n-1);a.swap(1,2);}}fn main(){f(1);}";
  const { h } = run(src);
  const views = infer(src, h.events);
  const methods = h.tree.nodes.map(
    (n) => views.instances.get(n.entry.id)?.primary?.fields.method,
  );
  expect(methods[0]).toBe("reverse");
  expect(methods[1]).not.toBe("reverse");
});
it("木の再番号付け・閉路・非連結・重み付きグラフを検証", () => {
  const g = { points: [{}, {}, {}], weights: [0, 0, 1, 0, 0, 1, 1, 1, 0] };
  expect(run(generate(g, true)).get("total")).toEqual([3, 2, 3]);
  expect(() =>
    generate({ ...g, weights: [0, 1, 1, 1, 0, 1, 1, 1, 0] }, true),
  ).toThrow("閉路");
  expect(() => generate({ ...g, weights: Array(9).fill(0) }, true)).toThrow(
    "届かない",
  );
  expect(
    run(generate({ ...g, weights: [0, 2, 9, 2, 0, 3, 9, 3, 0] }, false)).get(
      "dist",
    ),
  ).toEqual([0, 2, 5]);
});
it("候補の参照位置、予測と推定を実測から取得", async () => {
  const { h } = run(source("knapsack"));
  const choice = h.events
    .filter((e) => e.kind === "ArrayWrite" && e.name === "dp")
    .map((e) =>
      transition(
        h.events,
        e,
        h.at(e.step).vars.find((v) => v.name === "dp").cols,
      ),
    )
    .find((c) => c?.decision >= 0);
  expect(choice.pair.every((t) => t.indices.length)).toBe(true);
  vi.stubGlobal("localStorage", {});
  try {
    const { predict } = await import("../src/studio/Practice");
    const b = run(source("bubble_sort")).h;
    expect(predict(b, 0).value).toBe(3);
  } finally {
    vi.unstubAllGlobals();
  }
  const ns = [2, 4, 6, 8, 12, 16, 20, 24];
  expect(
    estimate(
      ns,
      ns.map((n) => n * n + 7),
    ),
  ).toContain("n²");
});
it("長い履歴で配列の位置情報を共有し逆方向の再計算を制限する", () => {
  const h = run("fn main(){let mut a=[0;512];for i in 0..3600{a[i%512]=i;}}").h;
  const writes = h.events.filter((e) => e.kind === "ArrayWrite");
  const a = h.at(writes[0].step).vars[0];
  expect(h.at(writes[1].step).vars[0].keys).toBe(a.keys);
  const n = h.events.length,
    seq = initial(),
    expected = [];
  for (const e of h.events) {
    apply(seq, e);
    if (e.step > n - 256) expected.push(seq.vars[0].value);
  }
  const begin = h.replayedEvents;
  for (let i = 0; i < 256; i++)
    expect(h.at(n - i).vars[0].value).toEqual(expected[255 - i]);
  expect(h.checkpointCount).toBeLessThanOrEqual(17);

  expect(h.replayedEvents - begin).toBeLessThan((256 * n) / 128);
}, 15000);
it("経路復元中の配列書き込みを距離更新と区別する", () => {
  const { h } = run(source("dijkstra"));
  const writes = h.events.filter((e) => e.kind === "ArrayWrite");
  expect(
    samplePhase(
      "dijkstra.rs",
      writes.find((e) => e.name === "dist" && e.index === 0),
    ),
  ).toBe(0);
  expect(
    samplePhase(
      "dijkstra.rs",
      writes.find((e) => e.name === "dist" && e.index !== 0),
    ),
  ).toBe(4);
  expect(
    samplePhase(
      "dijkstra.rs",
      writes.find((e) => e.name === "path"),
    ),
  ).toBe(5);
});
