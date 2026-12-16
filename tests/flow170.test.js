import { pathEdge } from "../src/visualization/More";
import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History, apply, initial } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { search } from "../src/graph/search";
import { watch } from "../src/explore/watch";
import { matches } from "../src/explore/condition";
function trace(source) {
  const r = JSON.parse(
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
      { input: source, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
    ),
  );
  if (r.Err) throw Error(JSON.stringify(r.Err).slice(0, 180));
  return r.Ok;
}
const source = (id) => samples.find((s) => s.file === id + ".rs").source;
it("21 教材の主対象と計算結果を照合する", () => {
  const outputs = {
    diameter: "直径 4",
    centroid: "重心の親 [1, 3, 1, -1, 5, 3, 5]",
    offline: "連結 [0, 1, 1, 1]",
    fibheap: "抽出 [1, 2, 3, 4, 6, 7, 8, 9]",
    pairheap: "抽出 [1, 2, 3, 4, 6, 7, 9]",
    intervaltree: "重なる区間 [3, 1, 2]",
    profile: "敷き方 11",
    recover: "最小 6 / 逆順 [3, 2, 1, 0]",
    chancegame: "勝率 12/16",
    zsearch: "一致 [0, 2, 6]",
    myers: "最短編集数 5",
    wildcard: "一致 1",
    karatsuba: "積 7006652",
    rankmat: "階数 2",
    congruence: "解 [1, 2, 3]",
    idastar: "費用 5",
    beam: "経路（逆順） [5, 3, 2, 0]",
    mcts: "試行 32 / 推奨 2",
    hungarian: "最小費用 5 / [1, 0, 2]",
    arborescence: "最小費用 8 / 親 [-1, 0, 1, 2]",
    stable: "相手 [1, 0, 2]",
  };
  for (const [key, ans] of Object.entries(outputs)) {
    const code = source(key),
      events = trace(code);
    expect(events.findLast((e) => e.kind === "Output").text, key).toContain(
      ans,
    );
    expect(infer(code, events).primary?.fields.atlas, key).toBe(key);
  }
}, 60000);
it("重複キー、無解、境界と入力変更を検証", () => {
  const out = (k, from, to) =>
    trace(source(k).replace(from, to)).findLast((e) => e.kind === "Output")
      .text;
  for (const k of ["fibheap", "pairheap"])
    expect(out(k, /let keys = .*;/, "let keys = [2,1,2,1,0];")).toContain(
      "[0, 1, 1, 2, 2]",
    );
  expect(out("congruence", "[0, 1, 1, 5]", "[2, 1, 0, 5]")).toContain(
    "一意解なし",
  );
  expect(out("profile", "let w = 4", "let w = 3")).toContain("敷き方 0");
  expect(out("wildcard", "-2, -1, 5", "-2, -1, 6")).toContain("一致 0");
  expect(out("myers", /let b = .*;/, "let b = [1,2,3,1,2,2,1];")).toContain(
    "編集数 0",
  );
}, 20000);
it("2 通りの挿入と不完全な整列を区別", () => {
  for (const body of [
    "while j>0 && z[j-1]>key{z[j]=z[j-1];j-=1;}z[j]=key;",
    "while j>0 && z[j-1]>z[j]{z.swap(j,j-1);j-=1;}",
  ]) {
    const src =
      "fn main(){let mut z=[5,3,2,4,1];for i in 1..5{let key=z[i];let mut j=i;" +
      body +
      "}}";
    const detect = (s) => infer(s, trace(s)).primary?.fields.method;
    expect(detect(src)).toBe("insertion");
    expect(detect(src.replace("1..5", "1..3"))).not.toBe("insertion");
  }
});
it("有向・未到達・同一頂点の経路を既存手法と照合", () => {
  let seed = 317;
  for (let k = 0; k < 160; k++) {
    const n = 2 + (k % 8);
    const weights = Array.from({ length: n * n }, (_, i) => {
      seed = (seed * 48271) % 2147483647;
      return i % (n + 1) === 0 || seed % 5 < 3 ? 0 : 1 + (seed % 4);
    });
    const g = {
      start: k % n,
      goal: (k * 7 + 1) % n,
      weights,
      points: Array.from({ length: n }, (_, x) => ({ x, y: 0 })),
    };
    if (k % 9 === 0) g.goal = g.start;
    const last = (key, b = false) => search(g, key, b).at(-1);
    expect(last("bellman").cost).toBe(last("dijkstra").cost);
    expect(last("zeroOne", true).cost).toBe(last("dijkstra", true).cost);
    expect(last("bidirectional").path.length).toBe(last("bfs").path.length);
    for (const t of [
      last("bidirectional"),
      last("bellman"),
      last("zeroOne", true),
    ]) {
      expect(t.done).toBe(true);
      if (t.path.length) {
        expect(t.path[0]).toBe(g.start);
        expect(t.path.at(-1)).toBe(g.goal);
        expect(
          t.path.slice(1).every((v, i) => weights[t.path[i] * n + v] > 0),
        ).toBe(true);
      }
    }
  }
});
it("式の優先順位、短絡評価、変化位置", () => {
  const h = new History(
    trace("fn main(){let mut a=[2,4];a[0]=4;a[1]=4;a[1]=2;}"),
  );
  const v = h.at(h.events.length).vars;
  expect(watch("(a[1 - 1] + a[1]) * 2 == 12 && a.len() > 1")(v)).toBe(true);
  expect(watch("true || a[4] == 1")(v)).toBe(true);
  expect(() => watch("a[0]/0")(v)).toThrow();
  expect(() => watch("alert(1)")).toThrow();
  expect(matches(h, "変化 a[1] + a[0]")).toEqual(
    h.events
      .filter((e) => e.kind === "ArrayWrite" && e.index + e.value !== 5)
      .map((e) => e.step),
  );
});
it("検索、学習、DP 復元と依存図", async () => {
  vi.stubGlobal("localStorage", {});
  try {
    const { filterCatalog, catalog } = await import("../src/studio/Catalog");
    expect(catalog).toHaveLength(170);
    expect(catalog.filter((c) => c.group === "その他")).toEqual([]);
    expect(filterCatalog("PROFILE", "DP", "上級")).toHaveLength(1);
    const { drills } = await import("../src/studio/Quiz");
    const { pathTo, links } = await import("../src/visualization/Lineage");
    const events = trace(source("knapsack"));
    const w = events.findLast(
      (e) => e.kind === "ArrayWrite" && e.name === "dp",
    );
    expect(pathTo(events, w, 9).map((r) => r.target.index)).toEqual([
      44, 30, 21, 9,
    ]);
    expect(links(events, w.step).length).toBeGreaterThan(0);
    expect(drills(events, "穴埋め").length).toBeGreaterThan(0);
    const q = drills(events, "間違い探し")[0];
    const bubble = trace(source("bubble_sort"));
    expect(drills(bubble, "間違い探し").length).toBeGreaterThan(0);
    expect(drills(bubble, "穴埋め")[0].answer).toBe("5");
    expect(q.options).toContain(q.answer);
    expect(q.options).toHaveLength(3);
  } finally {
    vi.unstubAllGlobals();
  }
});
it("一括再生の直前値・書き手・キャッシュ済み状態が逐次適用と一致", () => {
  const events = trace(
    "fn main(){let mut a=vec![0;64];for i in 0..1000{a[i%64]=i;if i%37==0{a.swap(0,1);}if i%50==0{a.push(i);a.pop();}}}",
  );
  const h = new History(events),
    s = initial(),
    values = new Map();
  for (const e of events) {
    apply(s, e);
    if (e.step % 79 === 0) values.set(e.step, s.vars[0]);
  }
  const saved = [];
  for (const [n, v] of Array.from(values).reverse()) {
    const a = h.at(n).vars[0];
    expect(a).toEqual(v);
    saved.push([a, v]);
  }
  for (const [a, v] of saved) expect(a).toEqual(v);
}, 15000);
it("IDA* は順方向、ビーム探索は逆順の復元配列から有向辺を選ぶ", () => {
  for (const id of ["idastar", "beam"]) {
    const path = id === "beam" ? [2, 1, 0] : [0, 1, 2];
    expect(pathEdge(id, path, 0, 1)).toBe(true);
    expect(pathEdge(id, path, 1, 0)).toBe(false);
    expect(pathEdge(id, path, 1, 2)).toBe(true);
  }
  expect(pathEdge("diameter", [0, 1, 2], 1, 0)).toBe(true);
});
