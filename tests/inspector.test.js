import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { History } from "../src/playback/history";
import {
  current,
  explain,
  graph,
  inputs,
  inferOperation,
  producer,
  title,
} from "../src/inspector/flow";
import { memory } from "../src/inspector/Memory";

function trace(source) {
  return new History(
    JSON.parse(
      execFileSync(
        "cargo",
        ["run", "-q", "-p", "rust-engine", "--example", "trace"],
        { input: source, encoding: "utf8" },
      ),
    ),
  );
}

it("結果から実際の入力に遡り、ピン留め中も未来の値を参照しない", () => {
  const h = trace("fn main(){let a=10;let b=20;let c=a+b;let d=c*2;}");
  const d = { name: "d", scope: 0 };
  const at = (n) => current(h, n, h.at(n), d);
  expect(at(6)).toBeUndefined();
  const g = graph(h, at(8));
  expect([...g.nodes.values()].map((n) => n.label)).toEqual([
    "d = 60",
    "c = 30",
    "a = 10",
    "b = 20",
  ]);
  expect(g.edges).toHaveLength(3);
  expect(explain(h, h.events[7])).toContain("乗算");
  expect(explain(h, h.events[7])).toContain("c = 30");
  expect(inferOperation(h, h.events[1])).toBeUndefined();
});

it("交換後の要素、削除による添字移動、条件の辺を区別する", () => {
  const h = trace(
    "fn main(){let mut v=vec![2,8,6];if v[1]>v[2]{v.swap(1,2);}v.remove(0);}",
  );
  const v = h.at(h.events.length).vars[0];
  const o = producer(v, 1);
  expect(title(h, o)).toBe("v[2] = 8");
  expect(title(h, inputs(h, o)[0])).toBe("v[1] = 8");
  expect(inferOperation(h, h.events[o.step - 1])[0]).toBe("条件付き交換");
  expect(graph(h, o).edges.some((e) => e.control)).toBe(true);
  expect(graph(h, o, false).edges.some((e) => e.control)).toBe(false);
  expect(h.at(2).vars[0].cells[1].step).toBe(2);
});

it("変数名に依存せず、累積と表の参照を推定する", () => {
  const h = trace(
    "fn main(){let mut q=0;let mut w=vec![2,3,0];q+=w[1];w[2]=w[0]+w[1];}",
  );
  const labels = h.events.map((e) => inferOperation(h, e)?.[0]);
  expect(labels).toContain("累積加算");
  expect(labels).toContain("表の更新（DP 候補）");
});

it("呼び出し中の参照と復帰後の書き戻しを追う", () => {
  const h = trace(
    "fn inc(x:&mut [i32],y:&i32){x[0]+=*y;} fn main(){let mut a=vec![1,5];let n=4;inc(&mut a,&n);}",
  );
  const entry = h.events.find((e) => e.kind === "FunctionEntered");
  const state = h.at(entry.step);
  const m = memory(state);
  expect(m.heap.map((v) => v.name)).toEqual(["a"]);
  expect(m.stack[1].rows.map((r) => r.target)).toEqual([
    "&mut a · S0",
    "& n · S0",
  ]);
  expect(
    current(h, entry.step, state, { scope: 0, name: "a", index: 0 }).step,
  ).toBe(2);
  const end = h.at(h.events.length);
  expect(memory(end).stack).toHaveLength(1);
  const labels = [...graph(h, producer(end.vars[0], 1)).nodes.values()].map(
    (n) => n.label,
  );
  expect(labels).toContain("x[1] = 5");
  expect(labels).not.toContain("n = 4");
});

it("再帰の戻り値と演算を結び、旧形式の履歴にも対応する", () => {
  const h = trace(
    "fn f(n:i32)->i32{if n==0{return 1;} f(n-1)*n}fn main(){let x=f(3);}",
  );
  const result = h.events.findLast((e) => e.kind === "FunctionReturned");
  expect(inferOperation(h, result)[0]).toBe("再帰結果の利用");
  const old = new History(h.events.map(({ flow, ...e }) => e));
  expect(graph(old, result).nodes.size).toBe(1);
});
it("配列の初期化と論理積の比較は要素・式ごとに入力を分ける", () => {
  const h = trace(
    "fn main(){let a=1;let b=2;let m=vec![vec![a,b],vec![b,a]];let ok=a>0 && b>0;}",
  );
  const v = h.at(h.events.length).vars[2];
  expect(inputs(h, producer(v, 1)).map((o) => o.step)).toEqual([4]);
  expect(inputs(h, producer(v, 3)).map((o) => o.step)).toEqual([2]);
  expect(
    h.events
      .filter((e) => e.kind === "Comparison")
      .map((e) => e.flow.inputs.map((o) => o.step)),
  ).toEqual([[2], [4]]);
});

it("交換した要素ごとに交換前の値と両方の添字をたどる", () => {
  const h = trace(
    "fn main(){let mut a=vec![10,20];let i=0;let j=i+1;a.swap(i,j);}",
  );
  const a = h.at(h.events.length).vars[0];
  const labels = (o) => inputs(h, o).map((input) => title(h, input));
  expect(labels(producer(a, 0))).toEqual(["a[1] = 20", "i = 0", "j = 1"]);
  expect(labels(producer(a, 1))).toEqual(["a[0] = 10", "i = 0", "j = 1"]);
  expect(labels(producer(a))).toEqual([
    "a[1] = 20",
    "a[0] = 10",
    "i = 0",
    "j = 1",
  ]);
});

it("行の一部を更新してから行列にコピーしても未更新の列の生成元を保つ", () => {
  const h = trace(
    "fn main(){let a=1;let b=2;let mut row=vec![a,b];row[0]=a+10;let m=vec![row];}",
  );
  const m = h.at(h.events.length).vars.at(-1);
  const path = (index) =>
    [...graph(h, producer(m, index)).nodes.values()].map((n) => n.label);
  expect(path(1)).toEqual(["m[0][1] = 2", "row[1] = 2", "b = 2"]);
  expect(path(0)).toEqual(["m[0][0] = 11", "row[0] ← 11", "a = 1"]);
});

it("括弧付き配列コピーで各要素の生成元を保つ", () => {
  const h = trace(
    "fn main(){let x=1;let y=2;let mut a=vec![x,y];a[0]=x+10;let b=(a);}",
  );
  const b = h.at(h.events.length).vars.at(-1);
  expect(
    [...graph(h, producer(b, 1)).nodes.values()].map((n) => n.label),
  ).toEqual(["b[1] = 2", "a[1] = 2", "y = 2"]);
});

it("参照外しで配列を返しても各要素の生成元を保つ", () => {
  const h = trace(
    "fn clone_vec(v:&Vec<i32>)->Vec<i32>{ *v }fn main(){let x=1;let y=2;let mut a=vec![x,y];a[0]=x+10;let b=clone_vec(&a);}",
  );
  const b = h.at(h.events.length).vars.at(-1);
  const labels = [...graph(h, producer(b, 1)).nodes.values()].map(
    (n) => n.label,
  );
  expect(labels).toContain("v[1] = 2");
  expect(labels).toContain("y = 2");
  expect(labels).not.toContain("x = 1");
});

it("参照先の更新後に代入・明示的な return で配列をコピーする", () => {
  const h = trace(
    "fn f(v:&mut Vec<i32>)->Vec<i32>{v[0]=11;let mut c=vec![0,0];c=(* /* copy */ v);return (*v);}fn main(){let x=1;let y=2;let a=vec![x,y];let mut z=a;let b=f(&mut z);}",
  );
  const change = h.events.find(
    (e) => e.kind === "VariableChanged" && e.name === "c",
  );
  const result = h.events.find((e) => e.kind === "FunctionReturned");
  for (const e of [change, result]) {
    const labels = [...graph(h, { step: e.step, index: 1 }).nodes.values()].map(
      (n) => n.label,
    );
    expect(labels).toContain("y = 2");
    expect(labels).not.toContain("v[0] ← 11");
    const [first] = inputs(h, { step: e.step, index: 0 });
    expect(title(h, first)).toBe("v[0] ← 11");
  }
});

it("関数から返された行の各列を対応する引数までたどる", () => {
  const h = trace(
    "fn row(x:i32,y:i32)->Vec<i32>{let mut r=vec![x,y];r[0]=x+10;r} fn main(){let a=1;let b=2;let m=vec![row(a,b)];}",
  );
  const m = h.at(h.events.length).vars.at(-1);
  const path = (index) =>
    [...graph(h, producer(m, index)).nodes.values()].map((n) => n.label);
  expect(path(1)).toEqual([
    "m[0][1] = 2",
    "row → [11, 2]",
    "r[1] = 2",
    "y = 2",
    "b = 2",
  ]);
  expect(path(0)).toEqual([
    "m[0][0] = 11",
    "row → [11, 2]",
    "r[0] ← 11",
    "x = 1",
    "a = 1",
  ]);
});

it("反復で作った配列引数の各要素を元の読み取り位置までたどる", () => {
  const h = trace(
    "fn f(v:Vec<i32>){let z=v[0];} fn main(){let left=10;let right=20;let a=vec![left,right];f(vec![a[1];2]);}",
  );
  const entry = h.events.find((e) => e.kind === "FunctionEntered");
  const v = h.at(entry.step).vars[0];
  for (const index of [0, 1]) {
    const [input] = inputs(h, producer(v, index));
    expect(title(h, input)).toBe("a[1] = 20");
    expect(h.events[input.step - 1].kind).toBe("ArrayRead");
    const labels = [...graph(h, producer(v, index)).nodes.values()].map(
      (n) => n.label,
    );
    expect(labels).toContain("right = 20");
    expect(labels).not.toContain("left = 10");
  }
});

it("同じ関数に渡した直接コピー・反復・借用の入力を引数ごとに区別する", () => {
  const h = trace(
    "fn f(c:Vec<i32>,r:Vec<i32>,s:&[i32]){} fn main(){let a=1;let b=2;let mut v=vec![a,b];v[0]=9;f((v),vec![v[1];2],&v);}",
  );
  const entry = h.events.find((e) => e.kind === "FunctionEntered");
  const [c, r, s] = h.at(entry.step).vars;
  for (const v of [c, s]) {
    expect(title(h, inputs(h, producer(v, 0))[0])).toBe("v[0] ← 9");
    expect(title(h, inputs(h, producer(v, 1))[0])).toBe("v[1] = 2");
  }
  expect(title(h, inputs(h, producer(r, 0))[0])).toBe("v[1] = 2");
});

it("配列の読み取りステップから値と添字の両方をたどる", () => {
  const h = trace("fn main(){let a=vec![10,20];let i=1;let x=a[i];}");
  const read = h.events.find((e) => e.kind === "ArrayRead");
  const labels = (e) =>
    [...graph(h, { step: e.step }).nodes.values()].map((n) => n.label);
  expect(labels(read)).toContain("i = 1");
  expect(labels(h.events.find((e) => e.name === "x"))).toContain("i = 1");
  expect(inputs(h, read).map((o) => title(h, o))).toEqual([
    "a[1] = 20",
    "i = 1",
  ]);
});

it("同じ式の別の読み取りや演算の入力を添字に混ぜない", () => {
  const h = trace(
    "fn main(){let a=vec![10,20];let i=0;let j=1;let n=7;let x=n+a[i]+a[j]+a[i]+a[0];}",
  );
  const reads = h.events.filter((e) => e.kind === "ArrayRead");
  expect(reads.map((e) => inputs(h, e).map((o) => title(h, o)))).toEqual([
    ["a[0] = 10", "i = 0"],
    ["a[1] = 20", "j = 1"],
    ["a[0] = 10", "i = 0"],
    ["a[0] = 10"],
  ]);
});
