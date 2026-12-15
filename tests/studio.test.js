import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History, apply, initial } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { rows } from "../src/explore/activity";
import { guide } from "../src/studio/guide";
import { sources, summary } from "../src/studio/Memo";
import { inputs, parseField, patchInput, chars } from "../src/studio/input";
const example = (id) => samples.find((s) => s.file === id + ".rs").source;
function run(source) {
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: source, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 },
    ),
  );
  const h = new History(events),
    views = infer(source, events);
  const get = (k) =>
    h.at(events.length).vars.findLast((v) => v.name === k)?.value;
  return {
    events,
    h,
    views,
    get,
    text: events.findLast((e) => e.kind === "Output")?.text,
  };
}
const load = (id) => run(example(id));
it("単純な隣接交換と、別関数で比較と交換を行うソートを区別する", () => {
  const src =
    "fn cmp(x:i32,y:i32)->bool{x>y} fn sort(v:&mut [i32]){for i in 0..v.len(){for j in 1..v.len()-i {if cmp(v[j-1],v[j]){v.swap(j-1,j);}}}}fn main(){let mut x=[3,1,4,2];sort(&mut x);}";
  expect(run(src).views.frames.get("sort").primary.fields.method).toBe(
    "bubble",
  );
  expect(load("bubble_sort").views.primary.fields.method).toBe("bubble");
  expect(
    run(
      "fn main(){let mut a=[4,3,2,1];for i in 1..4 {if a[i-1]>a[i]{a.swap(i-1,i);}}}",
    ).views.primary?.fields.method,
  ).toBeUndefined();
}, 15000);
it("再帰の改名と保存値の再利用、大小の入力と途中の呼び出しを追う", () => {
  for (const n of [2, 6, 8]) {
    const [a, b] = sources(n).map((s) => run(s.replaceAll("fib", "solve")).h);
    const end = a.tree.nodes.length;
    expect(a.tree.pattern).toBe("フィボナッチ型再帰");
    expect(summary(a, end).result).toBe(summary(b, end).result);
    expect(summary(a, 1).result).toBeUndefined();
    expect(summary(b, 0).show).toHaveLength(0);
    if (n > 2) {
      expect(b.tree.pattern).toBe("メモ化再帰");
      expect(b.tree.nodes.length).toBe(2 * n - 1);
      expect(summary(b, end).cached.length).toBe(n - 2);
    }
  }
  expect(() => sources(11)).toThrow();
}, 20000);
it("長い履歴を双方向にシークして一括再生・行検索と照合する", () => {
  const { h, events } = run(
    "fn main(){let mut x=0;\nfor i in 0..5500{\nx+=1;\n}\n}",
  );
  expect(events.length).toBeGreaterThan(20000);
  expect(rows(h, { line: 3 }).length).toBe(5500);
  const snap = new Map();
  const steps = [
    0,
    1,
    2,
    126,
    127,
    128,
    129,
    18923,
    20001,
    events.length - 1,
    events.length,
  ];
  for (const step of steps) {
    const ref = initial();
    for (let i = 0; i < step; i++) apply(ref, events[i]);
    snap.set(step, ref);
  }
  for (const step of [...steps, ...steps.reverse()])
    expect(h.at(step)).toEqual(snap.get(step));
}, 20000);
it("初期値だけを書き換え、木・行列・文字列の形式と範囲を検証する", () => {
  const s = example("hld"),
    field = inputs(s)[0];
  expect(() => parseField(field, "-1,0,2", "木")).toThrow();
  expect(
    run(patchInput(s, field, parseField(field, "-1,0,0,2,2,4", "木"))).get(
      "head",
    ),
  ).toEqual([0, 1, 0, 3, 0, 0]);
  const matrix = inputs(example("cuts"))[0];
  expect(() => parseField(matrix, "1 2\n1", "行列")).toThrow();
  expect(() => parseField(field, "9007199254740992", "配列")).toThrow();
  const str = inputs(example("manacher"))[0];
  expect(chars(parseField(str, "ABあBA", "文字列")[0])).toBe("ABあBA");
  expect(inputs("fn main(){let a=[0;4];}")).toEqual([]);
});
it("専用図は変数の名前やリテラルの変更を許容し演算変更では保留する", () => {
  const src = example("gcd")
    .replaceAll("remainders", "terms")
    .replace("[252,105]", "[81,30]");
  const { views, text, events, h } = run(src);
  expect(views.primary.name).toBe("terms");
  expect(views.primary.fields.atlas).toBe("gcd");
  expect(text).toContain("3");
  expect(
    guide(
      h,
      events.find((e) => e.kind === "ArrayWrite"),
      views.primary,
    ),
  ).toContain("余り");
  expect(
    run(src.replace("a%b", "a-a")).views.primary?.fields.atlas,
  ).toBeUndefined();
});
it("橋、関節点、オイラー路と両端キューの結果を照合する", () => {
  expect(load("cuts").get("cut")).toEqual([0, 0, 1, 1, 0, 0]);
  const e = load("euler"),
    p = e.get("path");
  expect(p.length).toBe(7);
  const a = e.get("edge").slice();
  for (let j = 1; j < p.length; j++) {
    const x = p[j - 1],
      y = p[j];
    expect(a[5 * x + y]).toBe(1);
    a[5 * x + y] = a[5 * y + x] = 0;
  }
  expect(a.every((x) => !x)).toBe(true);
  expect(load("zero_one").get("dist")).toEqual([0, 0, 0, 1, 1]);
}, 15000);
it("B木のキーの順序と葉の深さ、Treap のヒープ条件、重鎖を確認する", () => {
  const { get } = load("btree"),
    list = [],
    leaves = new Set();
  function visit(u, d) {
    const n = get("count")[u];
    expect(n).toBeGreaterThan(0);
    expect(n).toBeLessThanOrEqual(3);
    for (let i = 0; i <= n; i++) {
      const c = get("child")[4 * u + i];
      if (c >= 0) visit(c, d + 1);
      else leaves.add(d);
      if (i < n) list.push(get("keys")[3 * u + i]);
    }
  }
  visit(get("root"), 0);
  expect(list).toEqual([...get("input")].sort((a, b) => a - b));
  expect(leaves.size).toBe(1);
  const treap = load("treap");
  treap.get("parent").forEach((p, i) => {
    if (p >= 0)
      expect(treap.get("priority")[p]).toBeGreaterThan(
        treap.get("priority")[i],
      );
  });
  expect(load("hld").get("head")).toEqual([0, 0, 2, 3, 0, 2, 0, 7, 0]);
}, 15000);
it("3 種類の DP と復元結果が一致する", () => {
  const interval = load("interval");
  expect(interval.get("dp")[3]).toBe(2900);
  expect(interval.get("path")).toEqual([1, 0, 2]);
  expect(load("digits").text).toContain("256　最大の例 [3, 8, 8]");
  const tree = load("treedp");
  expect(tree.get("path")).toHaveLength(5);
  for (const i of tree.get("path"))
    expect(tree.get("path")).not.toContain(tree.get("parent")[i]);
}, 15000);
it("数学例を検算し、FFT を直接計算した離散フーリエ変換と比較する", () => {
  expect(load("gcd").get("a")).toBe(21);
  expect(load("power").get("result")).toBe(323);
  expect(load("sieve").get("result")).toEqual([
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47,
  ]);
  const fft = load("fft");
  for (const [name, fn] of [
    ["real", Math.cos],
    ["imag", Math.sin],
  ])
    fft.get(name).forEach((x, k) => {
      const expected = fft
        .get("signal")
        .reduce((s, v, i) => s + v * fn((-2 * Math.PI * i * k) / 8), 0);
      expect(Math.abs(x / 10000 - expected)).toBeLessThan(0.001);
    });
}, 20000);
it("試行を取り消した後の部分和、クイーン、数独を検証する", () => {
  const sub = load("subset");
  expect(sub.get("sum")).toBe(11);
  expect(
    sub.events.some(
      (e) => e.kind === "ArrayWrite" && e.name === "choice" && e.value === 0,
    ),
  ).toBe(true);
  const q = load("queens").get("pos");
  for (const d of [-1, 0, 1])
    expect(new Set(q.map((v, i) => v + d * i)).size).toBe(6);
  expect(run(example("queens").replace("n = 6", "n = 3")).text).toBe("解なし");
  const b = load("sudoku").get("board");
  for (let i = 0; i < 9; i++)
    for (const group of [
      (j) => 9 * i + j,
      (j) => 9 * j + i,
      (j) =>
        27 * Math.floor(i / 3) + 3 * (i % 3) + 9 * Math.floor(j / 3) + (j % 3),
    ]) {
      expect(Array.from({ length: 9 }, (_, j) => b[group(j)]).sort()).toEqual([
        1, 2, 3, 4, 5, 6, 7, 8, 9,
      ]);
    }
}, 20000);
it("追加ソートは重複した数と 0 を保持する", () => {
  for (const id of ["radix", "counting", "shell"]) {
    const s = example(id),
      f = inputs(s)[0];
    expect(run(patchInput(s, f, [[5, 1, 0, 5, 10, 1]])).get("data")).toEqual([
      0, 1, 1, 5, 5, 10,
    ]);
  }
}, 15000);
it("最大ヒープと集合で重複を除き、途中の根が最大値になる", () => {
  const { h, events, get } = load("priority");
  expect(get("output")).toEqual([9, 8, 5, 3, 2, 1]);
  for (const e of events.filter(
    (e) => e.kind === "VariableChanged" && e.name === "heap",
  )) {
    const a = h.at(e.step).vars.find((v) => v.name === "heap").value;
    if (a.length) expect(a[0]).toBe(Math.max(...a));
  }
});
it("タプル分解はフィールドごとに直前の生成元を参照する", () => {
  const { events } = run(
    "fn main(){let mut pair=(10,20);pair.1=30;let (x,y)=pair;}",
  );
  const at = (n) =>
    events.find((e) => e.kind === "VariableDeclared" && e.name === n).flow
      .inputs;
  expect(at("x")).toEqual([
    { step: events.find((e) => e.kind === "ArrayCreated").step, index: 0 },
  ]);
  expect(at("y")).toEqual([
    { step: events.find((e) => e.kind === "ArrayWrite").step, index: 1 },
  ]);
});
it("コメントと補助関数の同名行列が main の配列入力を隠さない", () => {
  for (const before of [
    "fn helper(){let data=[[1]];}",
    "// let data=[[1]];\n",
  ]) {
    expect(inputs(before + "fn main(){let data=[2,3];}")).toMatchObject([
      { name: "data", matrix: false, data: [[2, 3]] },
    ]);
  }
});
