import { expect, it, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { overlay } from "../src/visualization/model";
import { chainOrder, trieLayout } from "../src/visualization/ExtraViews";
import { layoutLinks } from "../src/visualization/structures";
import { estimate } from "../src/comparison/estimate";
import { literal } from "../src/editor/literals";
import { evaluatePair, frame } from "../src/comparison/runner";
import { execute } from "../src/engine";
import { fromCode } from "../src/graph/search";
import { connect } from "../src/graph/edit";
import { rewrite } from "../src/graph/writeback";
vi.mock("../src/engine", () => ({ execute: vi.fn() }));
const code = (id) => samples.find((s) => s.file === id + ".rs").source;
function run(source) {
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: source, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  const spec = infer(source, events).primary,
    h = new History(events);
  const at = (step) => {
    const { vars } = h.at(step);
    return {
      info: overlay(vars, spec),
      value: (name) => vars.find((x) => x.name === name)?.value,
    };
  };
  return {
    events,
    spec,
    at,
    ...at(events.length),
    out: events.filter((e) => e.kind === "Output").map((e) => e.text),
  };
}
it("コメントと他関数を保存し、複数宣言や計算式は変更しない", () => {
  const s =
    'fn f(){let a=[9];} fn main(){// let a=[0];\nlet mut a=vec![2,3]; println!("a");}';
  expect(literal(s, "a").replace("[1]")).toBe(s.replace("[2,3]", "[1]"));
  for (const bad of [
    "let a=[0;3];",
    "let a=[9];let a=[0];",
    "let a=[1+2];",
    "let a=[1,/*x*/2];",
  ])
    expect(() => literal("fn main(){" + bad + "}", "a")).toThrow();
});
it("自作の合計と逆順を同じ入力で比較し、結果の型が違っても再生できる", async () => {
  execute.mockImplementation(async (source) => ({ Ok: run(source).events }));
  const custom = [
    {
      input: "nums",
      output: "sum",
      source:
        "fn main(){let nums=[1];let mut sum=0;for i in 0..nums.len(){sum+=nums[i];}}",
    },
    {
      input: "x",
      output: "",
      source: "fn main(){let mut x=vec![0];x.swap(0,x.len()-1);}",
    },
  ];
  const [a, b] = await evaluatePair([-1, -1], [4, 9, 1], () => true, custom);
  expect(a.initial).toEqual(b.initial);
  expect(a.result).toBe("14");
  expect(b.output).toEqual([1, 9, 4]);
  expect(frame(b, 999).done).toBe(true);
  expect(b.points.at(-1).swaps).toBe(1);
});
it("成長率は線形・二次・対数・一定を区別し、少ない実測や不安定な値は保留", () => {
  const ns = [1, 4, 8, 12, 16, 20, 24];
  expect(
    estimate(
      ns,
      ns.map((n) => (n * (n - 1)) / 2),
    ),
  ).toContain("n²");
  expect(
    estimate(
      ns,
      ns.map((n) => n + 8),
    ),
  ).toContain("O(n)");
  expect(estimate(ns, ns.map(Math.log2))).toContain("log n");
  expect(
    estimate(
      ns,
      ns.map(() => 5),
    ),
  ).toContain("O(1)");
  expect(estimate(ns.slice(0, 2), [1, 2])).toContain("不足");
  expect(estimate(ns, [9, 1, 9, 1, 9, 1, 9])).toContain("保留");
});
it("隣接行列と隣接リストの編集を再実行して照合する", () => {
  for (const id of ["dijkstra", "neighbors"]) {
    const source = code(id),
      r = run(source),
      g = fromCode(r.events, r.spec);
    const edited = connect(
      g,
      0,
      1,
      id === "neighbors",
      id === "neighbors" ? null : 9,
    );
    const patch = rewrite(source, r.spec, edited);
    const after = run(patch.source);
    expect(fromCode(after.events, after.spec).weights).toEqual(edited.weights);
    if (id === "neighbors")
      expect(() =>
        rewrite(source, r.spec, connect(g, 0, 1, true, 2)),
      ).toThrow();
  }
});
it("DP の復元経路は実行位置に従い、入力で解が変わる", () => {
  const sack = run(code("knapsack"));
  expect(sack.info.path).toEqual([44, 30, 21, 9, 0]);
  expect(
    sack.at(
      sack.events.find((e) => e.kind === "ArrayWrite" && e.name === "dp").step,
    ).info.path,
  ).toEqual([]);
  const lcs = run(code("lcs"));
  expect(lcs.value("found")).toEqual([2, 3, 2, 1]);
  expect(lcs.info.path[0]).toBe(55);
  expect(
    run(code("lcs").replace("[2, 4, 3, 1, 2, 1]", "[8]")).value("found"),
  ).toEqual([]);
});
it("重複一致と不一致、最小全域森、ワーシャルフロイド法を検証", () => {
  expect(run(code("kmp")).value("matches")).toEqual([0, 2, 4, 8]);
  expect(
    run(code("kmp").replace("pattern = [1, 2, 1]", "pattern = [9]")).value(
      "matches",
    ),
  ).toEqual([]);
  const g = run(code("kruskal"));
  expect(g.info.chosen.length).toBe(4);
  expect(g.value("total")).toBe(9);
  const d = run(code("floyd"));
  expect(d.value("dist")).toEqual([
    0, 3, 5, 6, 5, 0, 2, 3, 3, 6, 0, 1, 2, 5, 7, 0,
  ]);
});
it("連結リストの順序と循環防止、Trie の語末、区間和とコンテナを確認", () => {
  const c = run(code("chain"));
  expect(chainOrder(c.info.root, c.info.next, 5).nodes).toEqual([4, 0, 3, 2]);
  expect(chainOrder(0, [1, 0], 2).tail).toContain("循環");
  const trie = run(code("trie"));
  expect(trieLayout(trie.value("child"), 3).nodes.length).toBe(8);
  expect(trie.info.terminal.filter(Boolean)).toHaveLength(4);
  expect(run(code("segment")).value("total")).toBe(26);
  const rec = run(code("collections"));
  expect(rec.value("visits")).toEqual([0, 2, 1, 1]);
  expect(rec.value("counts")).toEqual([1, 2, 2, 1, 3, 1]);
});
it("赤黒木は挿入ごとに根が黒、赤の連続なし、黒高さが一致し探索順も保たれる", () => {
  for (const input of [
    [20, 10, 30, 25, 28, 5, 1, 40, 50],
    [8, 7, 6, 5, 4, 3, 2, 1],
    [1, 1, 2, 3, 4, 5, 6],
  ]) {
    const r = run(
      code("red_black").replace(
        /let data = .*;/,
        "let data = [" + input + "];",
      ),
    );
    const outputs = r.events.filter(
      (e) => e.kind === "Output" && e.text.includes("挿入"),
    );
    expect(outputs.length).toBe(new Set(input).size);
    outputs.forEach(({ step }, k) => {
      const { value, info } = r.at(step);
      const keys = value("key");
      expect(info.red[info.root]).toBe(0);
      expect(layoutLinks(keys, info).nodes.size).toBe(k + 1);
      const ordered = [];
      function walk(i) {
        if (i === keys.length) return 1;
        const l = walk(info.left[i]);
        ordered.push(keys[i]);
        const rr = walk(info.right[i]);
        expect(l).toBe(rr);
        if (info.red[i])
          expect(info.red[info.left[i]] + info.red[info.right[i]]).toBe(0);
        return l + 1 - info.red[i];
      }
      walk(info.root);
      expect(ordered).toEqual(
        [...new Set(input)].slice(0, k + 1).sort((a, b) => a - b),
      );
    });
  }
});
