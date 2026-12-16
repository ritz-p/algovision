import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { workExamples } from "../src/editor/workExamples";
import { inputExamples } from "../src/editor/inputExamples";
it("next の読み取りから代入変数と collect の要素をたどる", () => {
  const ex = inputExamples[1],
    events = trace(ex),
    ranges = inputIndex(ex.stdin, events);
  expect(destination(ex.stdin, events, ranges, 0).label).toBe("n");
  expect(destination(ex.stdin, events, ranges, 4).label).toBe("a[1]");
});
it("内側の同名配列が消えたら外側の一次元 DP に戻る", () => {
  const events = trace({
    source:
      "fn main(){let mut dp=vec![1;3];{let dp=vec![vec![0;2];2];}for i in 1..3{dp[i]=dp[i-1]+1;}}",
    stdin: "",
  });
  const first = events.find((e) => e.kind === "ArrayCreated");
  expect(dpTables(events)).toMatchObject([
    { name: "dp", created: first.step, cols: 0, scope: first.scope },
  ]);
});
it("同じスコープの再宣言で前の DP 表の有効期間が終わる", () => {
  const events = trace({
    source: "fn main(){let mut dp=vec![1;3];for i in 1..3{dp[i]=dp[i-1]+1;}}",
    stdin: "",
  });
  const first = events.find((e) => e.kind === "ArrayCreated");
  const step = events.length;
  events[step - 1] = { ...first, step, value: Array(8).fill(0) };
  expect(dpTables(events)[0]).toMatchObject({
    created: first.step,
    replaced: step,
  });
});
it("関数内と呼び出し元の同名 DP を混同しない", () => {
  const events = trace({
    source:
      "fn inner(){let mut dp=vec![1;3];for i in 1..3{dp[i]=dp[i-1]+1;}}fn main(){let mut dp=vec![1;4];inner();for i in 1..4{dp[i]=dp[i-1]+1;}}",
    stdin: "",
  });
  const tables = dpTables(events);
  expect(tables.map((t) => t.changes.length)).toEqual([2, 3]);
  expect(new Set(tables.map((t) => t.scope)).size).toBe(2);
});
it("任意の変数名を使った二次元 DP を実際の依存関係から推定", () => {
  const events = trace({
    source:
      "fn main(){let mut scores=vec![vec![1;4];4];for r in 1..4{for c in 1..4{scores[r][c]=scores[r-1][c]+scores[r][c-1];}}}",
    stdin: "",
  });
  const table = dpTables(events).find((t) => t.name === "scores");
  expect(table.cols).toBe(4);
  expect(table.changes.at(-1).sources.map((r) => r.index)).toEqual([11, 14]);
});
import {
  gridInput,
  gridSteps,
  graphSteps,
  dpTables,
  destination,
  latest,
} from "../src/editor/traceMaps";
import { inputGraph } from "../src/editor/inputGraph";
import { benchmark, generated, makeInput } from "../src/editor/experiments";
import {
  compareOutput,
  runCases,
  newCase,
  stdout,
  inputIndex,
} from "../src/editor/inputLab";
import { History } from "../src/playback/history";
function run(source, stdin) {
  return JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      {
        input: JSON.stringify([source, stdin]),
        encoding: "utf8",
        maxBuffer: 32 * 1024 * 1024,
      },
    ),
  );
}
const trace = ({ source, stdin }) => {
  const result = run(source, stdin);
  expect(result.Err?.message).toBeUndefined();
  return result.Ok;
};
it.each(workExamples.slice(0, 3))(
  "$title は入力辺と探索の履歴が対応する",
  (ex) => {
    const events = trace(ex);
    const g = inputGraph(ex.stdin);
    const steps = graphSteps(events, g, false, 0);
    expect(steps.some((x) => x.line)).toBe(true);
    expect(latest(steps, steps[2].step)).toEqual(steps[2]);
    expect(latest(steps, 0)).toBeUndefined();
    if (ex.title.includes("Dijkstra"))
      expect(stdout(events)).toBe("[0, 3, 2, 6, 7]\n");
    else {
      expect(new Set(stdout(events).trim().split("\n")).size).toBe(7);
      const h = new History(events);
      const edits = events.filter((e) => e.row_offsets);
      const rows = (step) =>
        h.at(step).vars.find((v) => v.name === "g").rowOffsets;
      expect(rows(edits.at(-1).step).at(-1)).toBe(16);
      expect(rows(edits[0].step).at(-1)).toBe(1);
    }
  },
);
it("向き・番号を切り替えたグラフで逆向きの辺を除く", () => {
  const text = "4 2\n1 2\n2 3";
  expect(inputGraph(text, 0).edges[0].from).toBe(1);
  expect(inputGraph(text, 1).edges[0].from).toBe(0);
  expect(inputGraph("2 1\n0 1", 1)).toBeUndefined();
  const events = [
    { step: 1, kind: "VariableDeclared", name: "u", value: 2 },
    { step: 2, kind: "VariableDeclared", name: "v", value: 1 },
  ];
  expect(graphSteps(events, inputGraph(text), false, 1).at(-1).line).toBe(2);
  expect(
    graphSteps(events, inputGraph(text), true, 1).at(-1).line,
  ).toBeUndefined();
});
it("ブロック・関数の同名配列を抜けたら盤面の追跡に戻る", () => {
  const events = trace({
    source:
      "fn inner(){let grid=[9,8];let z=grid[1];}fn main(){let grid=[[1,2],[3,4]];{let grid=[8];let z=grid[0];}let x=grid[0][1];inner();let y=grid[1][1];}",
    stdin: "",
  });
  expect(
    gridSteps(events, [
      ["A", "B"],
      ["C", "D"],
    ]).map((p) => p.index),
  ).toEqual([1, 3]);
});
it("隣接リストの途中と末尾への挿入で以前のセルの入力元を維持", () => {
  const events = trace({
    source:
      "fn main(){let a=2;let b=3;let c=4;let mut g=vec![vec![];2];g[1].push(a);g[0].push(b);g[1].push(c);let x=g[1][0];}",
    stdin: "",
  });
  const [first, second, third] = events.filter(
    (e) => e.kind === "VariableChanged" && e.name === "g",
  );
  const input = (name) =>
    events.find((e) => e.kind === "VariableDeclared" && e.name === name).step;
  expect(first.flow.cells[0][0].step).toBe(input("a"));
  expect(second.flow.cells[0][0].step).toBe(input("b"));
  expect(second.flow.cells[1][0]).toMatchObject({ step: first.step, index: 0 });
  expect(third.flow.cells[1][0]).toMatchObject({ step: second.step, index: 1 });
  expect(third.flow.cells[2][0].step).toBe(input("c"));
});
it("盤面を矩形で検証し実際の読み取りと結び付ける", () => {
  const ex = workExamples[3],
    events = trace(ex),
    grid = gridInput(ex.stdin);
  expect(gridSteps(events, grid.rows).map((p) => p.index)).toEqual(
    Array.from({ length: 40 }, (_, i) => i),
  );
  expect(gridInput("2 2\n猫犬\nSG").w).toBe(2);
  expect(gridInput("2 3\n...\n..")).toBeUndefined();
  expect(gridInput("2 3\n...")).toBeUndefined();
});
it("飛び越しのある再帰式と単純コピーを区別する", () => {
  const events = trace(workExamples[4]);
  const tables = dpTables(events);
  expect(tables.map((t) => t.name)).toContain("ways");
  expect(tables[0].changes.at(-1).sources.map((s) => s.index)).toEqual([9, 7]);
  expect(
    dpTables(
      trace({
        source: "fn main(){let mut a=vec![1;5];for i in 1..5{a[i]=a[i-1];}}",
        stdin: "",
      }),
    ),
  ).toEqual([]);
});
it("zip、入力値と添字、UTF-8 と重複値", () => {
  expect(stdout(trace(workExamples[5]))).toBe("0 7\n1 8\n2 9\n3 10\n");
  const stdin = "2 猫 猫 3 5 5 5",
    e = trace({ source: "fn main(){input!{w:[String],a:[i32]}}", stdin });
  const dest = (i) => destination(stdin, e, inputIndex(stdin, e), i)?.label;
  expect(dest(4)).toBe("w[1]");
  expect(dest(0)).toContain("長さ");
  expect(dest(10)).toBe("a[1]");
});
it("判定方法と欠落の区別", () => {
  const check = (a, b, mode, tolerance) =>
    compareOutput(
      a,
      { ...newCase(1), expected: b, judge: true },
      { mode, tolerance },
    );
  expect(check("1 2", "1\n  2", "words").status).toBe("AC");
  expect(check("1 2", "12", "words").status).toBe("WA");
  expect(check("1e-2 abc", "0.011 abc", "numeric", 0.002).status).toBe("AC");
  expect(check("1.5", "1.52", "numeric", 0.001).status).toBe("WA");
  expect(check("abc", "2", "numeric", 10).status).toBe("WA");
  expect(check("a", "a\nb", "exact").missing).toBe(true);
});
it("参照解との不一致を複数行の出力イベントに対応付ける", async () => {
  const result = [];
  const a = 'fn main(){input!{x:i32}println!("{}\\n{}",x,x+1);println!("ok");}';
  const b = 'fn main(){input!{x:i32}println!("{}\\n{}",x,x*x);println!("ok");}';
  const cases = [newCase(1, "3")];
  await runCases(
    a,
    cases,
    () => true,
    (_, r) => result.push(r),
    run,
    { reference: b },
  );
  const events = trace({ source: a, stdin: "3" });
  expect(result[0]).toMatchObject({
    status: "WA",
    reference: "3\n9\nok\n",
    mismatchLine: 2,
  });
  expect(events[result[0].step - 1].text).toBe("3\n4");
  await runCases(
    a,
    cases,
    () => true,
    (_, r) => result.push(r),
    run,
    { reference: "fn main(){input!{x:i32,y:i32}}" },
  );
  expect(result[1].status).toBe("RE");
  expect(result[1].detail).toContain("参照解");
});
it("境界入力・木・重み付き辺をシードで再現する", () => {
  expect(generated("boundary", 5, 0, 1, 1)[0].stdin).toContain("-2147483648");
  for (const kind of ["tree", "graph", "weighted"]) {
    const s = makeInput(kind, 10, 12, 0),
      g = inputGraph(s);
    expect(makeInput(kind, 10, 12, 0)).toBe(s);
    expect(g.tree).toBe(kind === "tree");
    expect(g.edges[0].weight !== undefined).toBe(kind === "weighted");
  }
});
it("操作回数を実測し失敗の後も続行、中断時は追加しない", async () => {
  const result = [];
  const src =
    "fn main(){input!{n:usize,a:[i32;n]}let mut sum=0;for &x in &a{sum+=x;}}";
  await benchmark(
    src,
    "array",
    8,
    1,
    1,
    () => true,
    (r) => result.push(r),
    run,
  );
  expect(result.map((r) => r.size)).toEqual([1, 2, 4, 8]);
  expect(result.at(-1).operations).toBeGreaterThan(result[0].operations);
  let active = true;
  const report = vi.fn();
  await benchmark(
    src,
    "tree",
    8,
    1,
    1,
    () => active,
    report,
    async () => {
      active = false;
      return { Ok: [] };
    },
  );
  expect(report).not.toHaveBeenCalled();
});
