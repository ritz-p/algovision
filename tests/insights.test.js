import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History, apply, initial } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { archive, verified } from "../src/studio/archive";
import { checks } from "../src/studio/checks";
import { equation } from "../src/explore/equation";
import { generate } from "../src/comparison/Generate";
import { difference } from "../src/comparison/Difference";
import { replay } from "../src/comparison/runner";

const example = (id) => samples.find((x) => x.file === id + ".rs").source;
function run(source) {
  return new History(
    JSON.parse(
      execFileSync(
        "cargo",
        ["run", "-q", "-p", "rust-engine", "--example", "trace"],
        { input: source, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
      ),
    ),
  );
}
it("追加教材の計算結果と可視化が一致する", () => {
  const answers = {
    edmonds: "最大流 9",
    push_relabel: "最大流 9",
    yen: "4 [0, 1, 2, 3, 4] / 5 [0, 2, 3, 4]",
    splay: "根 5",
    bplus: "範囲 [4, 6, 8, 9, 11, 13]",
    wavelet: "指定順位 2",
    persistent_uf: "集合数 [5, 4, 3, 3, 2]",
    rabin: "一致 [0, 4]",
    suffix_tree: "節点 11 葉 [-1, 0, 1, 2, -1, 3, -1, 4, -1, 5, 6]",
    pal_tree: "異なる回文 7",
    digit_sum: "個数 21",
    bitset: "到達 true",
    reroot: "距離の和 [11, 12, 12, 17, 17, 15, 20]",
    knuth: "最小費用 34",
    delaunay: "三角形 5 [0, 1, 5, 0, 4, 5, 1, 2, 5, 2, 3, 5, 3, 4, 5]",
    voronoi: "格子点数 [34, 46, 56, 35, 42, 34]",
    sweep: "交差 5 [5, 3, 5, 8, 8, 3, 8, 8, 11, 8]",
    pipeline: "点列 2 [8, 16]",
  };
  for (const [id, expected] of Object.entries(answers)) {
    const source = example(id),
      h = run(source);
    if (id !== "pipeline")
      expect(infer(source, h.events).primary.fields.atlas, id).toBe(id);
    expect(h.events.findLast((e) => e.kind === "Output").text, id).toBe(
      expected,
    );
  }
}, 60000);
it("3つ以上の要素から一時変数を経由した集約を検出する", () => {
  for (const [op, method] of [
    ["+", "sum"],
    ["*", "product"],
    ["^", "xor"],
  ]) {
    const src =
      "fn main(){let weights=[4,6,7,1];let mut score=1;for k in 0..4{let term=weights[k];score=score" +
      op +
      "term;}}";
    const h = run(src);
    expect(infer(src, h.events).primary.fields.method, op).toBe(method);
    expect(
      equation(
        h,
        h.events.find((e) => e.kind === "VariableChanged"),
      ),
    ).toContain("1 " + op + " 4");
    const no = src.replace("weights[k]", "weights[1]");
    expect(infer(no, run(no).events).primary?.fields.method).not.toBe(method);
  }
});
it("実際の比較・更新・DP の選択を説明する", () => {
  const h = run(example("knapsack"));
  const formulas = h.events.map((e) => equation(h, e));
  expect(formulas.some((s) => s.includes("候補") && s.includes("採用"))).toBe(
    true,
  );
  expect(formulas.some((s) => s.endsWith("不成立"))).toBe(true);
  const t = run("fn main(){let mut x=[1,2];x[0+1]+=3*4;}");
  expect(
    equation(
      t,
      t.events.find((e) => e.kind === "ArrayWrite"),
    ),
  ).toBe("x[1] = 2 + 12 = 14");
});
it("周回後だけ検査して誤った整列・範囲・回転を特定する", () => {
  for (const [id, name, from, to] of [
    ["bubble_sort", "arr", ">", "<"],
    ["selection_sort", "arr", "arr[j] <", "arr[j] >"],
    ["insertion_sort", "arr", "] >", "] <"],
    ["binary", "data", "mid + 1", "mid + 3"],
    ["avl", "", "while avl", "while false"],
  ]) {
    const src = example(id),
      rows = checks(run(src), id, name);
    expect(rows.length, id).toBeGreaterThan(1);
    expect(
      rows.filter((r) => !r.ok),
      id,
    ).toEqual([]);
    const bad = checks(run(src.replace(from, to)), id, name);
    expect(bad.at(-1)?.ok, id).toBe(false);
    expect(bad.at(-1)?.step, id).toBeGreaterThan(0);
  }
}, 30000);
it("長い履歴の差分形式を検証し、巻き戻しで結果を失わない", async () => {
  const src = 'fn main(){let mut x=0;for i in 0..5500{x+=1;}println!("{}",x);}',
    h = run(src);
  const state = initial(),
    saved = new Map();
  for (const e of h.events) {
    apply(state, e);
    if (e.step % 307 === 0 || e.step === h.events.length)
      saved.set(e.step, structuredClone(state));
  }
  for (const [step, s] of [...saved].reverse()) expect(h.at(step)).toEqual(s);
  expect(h.checkpointCount).toBeLessThanOrEqual(65);
  const json = archive(src, h.events, 900, true),
    data = JSON.parse(json),
    verify = async () => ({ Ok: h.events });
  console.log(
    "events, snapshots, compact/raw",
    h.events.length,
    h.checkpointCount,
    json.length,
    JSON.stringify(h.events).length,
  );
  expect(json.length).toBeLessThan(JSON.stringify(h.events).length * 0.6);
  expect((await verified(json, verify)).step).toBe(900);
  data.events.rows[5][1]++;
  await expect(verified(JSON.stringify(data), verify)).rejects.toThrow();
}, 20000);
it("同じシードで比較を再現し、同じ結果でも途中の違いを区別する", () => {
  expect(generate("random", 24, 7)).toEqual(generate("random", 24, 7));
  expect(generate("edge", 3, 0)).toEqual([-9999, 9999, 0]);
  expect(generate("reverse", 3, 0)).toEqual([3, 2, 1]);
  expect(() => generate("sorted", 25, 0)).toThrow();
  const src = example("bubble_sort");
  const ref = replay(run(src).events);
  function custom(s) {
    return replay(run(s).events, { input: "arr", source: s, output: "" });
  }
  expect(difference([ref, custom(src)])).toEqual({ same: true });
  const bad = difference([ref, custom(src.replace(">", "<"))]);
  expect(bad.same).toBe(false);
  expect(bad.n).toBe(1);
  const ok = difference([
    ref,
    custom(src.replace("for i", "arr.swap(0,2);for i")),
  ]);
  expect(ok.same).toBe(true);
  expect(ok.i).toBe(0);
});
it("操作、比較、整数の3段階にヒントを付ける", async () => {
  vi.stubGlobal("localStorage", {});
  try {
    const { questions } = await import("../src/studio/Quiz");
    const qs = questions(run(example("insertion_sort")).events);
    expect(new Set(qs.map((q) => q.level))).toEqual(
      new Set(["初級", "中級", "上級"]),
    );
    expect(qs.every((q) => q.hint.length > 0)).toBe(true);
  } finally {
    vi.unstubAllGlobals();
  }
});
