import { it, expect } from "vitest";
it.each(["BIT", "セグメント木"])(
  "自作 %s の更新と範囲取得を統合して追う",
  (name) => {
    const { source } = workExamples.find(
      (e) => e.title === "構造体で" + (name === "BIT" ? " " : "") + name,
    );
    const events = trace(source);
    expect(events.find((e) => e.kind === "Output").text).toBe("10");
    const t = structures(events, source)[0];
    expect(t.kind).toBe(name);
    expect(t.points.some((p) => p.write)).toBe(true);
    expect(inspect(t, events.length).groups.size).toBe(0);
  },
);
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { divergence } from "../src/editor/divergence";
import { History } from "../src/playback/history";
import { previousText, variableText } from "../src/playback/types";
import { workExamples } from "../src/editor/workExamples";
import { searchPath } from "../src/editor/searchPath";
import { graphSteps, dpTables } from "../src/editor/traceMaps";
import { inputGraph } from "../src/editor/inputGraph";
import { makeInput, validGenerated } from "../src/editor/experiments";
import { fitsFor } from "../src/comparison/estimate";
import { structures, inspect, coverage } from "../src/editor/structures";
import { runCases, newCase, stdout, outputStep } from "../src/editor/inputLab";
function trace(source, stdin = "") {
  const r = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      { input: JSON.stringify([source, stdin]), maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  expect(r.Err?.message).toBeUndefined();
  return r.Ok;
}
it("重み付き隣接リストの行を頂点と重みの組で表示する", () => {
  const events = trace(`fn main(){
    let mut g=vec![vec![];3];
    g[2].push((0,7)); g[0].push((1,1000000000)); g[0].push((2,-1));
    let copy=g.clone();
  }`);
  const h = new History(events);
  const v = h.at(events.length).vars.find((v) => v.name === "g");
  expect(variableText(v)).toBe("[[(1, 1000000000), (2, -1)], [], [(0, 7)]]");
  expect(previousText(v)).toBe("[[(1, 1000000000)], [], [(0, 7)]]");
  expect(
    variableText(h.at(events.length).vars.find((v) => v.name === "copy")),
  ).toBe(variableText(v));
  const first = events.find((e) => e.layout === "weighted");
  expect(variableText(h.at(first.step).vars.find((v) => v.name === "g"))).toBe(
    "[[], [], [(0, 7)]]",
  );
});
it("複製直後の重み付き隣接リストでは頂点の読み取りだけを辺として追跡する", () => {
  const events = trace(`fn main(){
    let mut g=vec![vec![];3];
    g[0].push((1,2));
    let copy=g.clone();
    for &(dest,w) in &copy[0] { println!("{} {}",dest,w); }
  }`);
  const reads = events.filter(
    (e) => e.kind === "ArrayRead" && e.name === "copy",
  );
  expect(reads.map((e) => e.value)).toEqual([1, 2]);
  const graph = {
    n: 3,
    edges: [
      { from: 0, to: 1, line: 2 },
      { from: 0, to: 2, line: 3 },
    ],
  };
  expect(graphSteps(events, graph, true, 0)).toEqual([
    { step: reads[0].step, from: 0, to: 1, line: 2 },
  ]);
});
it("BIT の pop と途中の remove を再生し、詰めた添字での更新と巻き戻しを保つ", () => {
  const source =
    "fn main(){let mut bit=vec![0,5,7,9];bit.pop();let x=bit.remove(1);bit[1]=8;}";
  const events = trace(source),
    s = structures(events, source)[0];
  const pop = events.find((e) => e.kind === "ArrayWrite" && e.value === null);
  const remove = events.find((e) => e.kind === "ArrayRemove");
  expect(inspect(s, pop.step).data).toEqual([0, 5, 7]);
  const shifted = inspect(s, remove.step);
  expect(shifted.data).toEqual([0, 7]);
  expect(shifted.ranges).toHaveLength(2);
  expect(shifted.message).toContain("削除");
  expect(inspect(s, events.length).data).toEqual([0, 8]);
  expect(inspect(s, events.length).message).toContain("7 → 8");
  expect(inspect(s, pop.step - 1).data).toEqual([0, 5, 7, 9]);
});
it("BIT の交換を再生し、巻き戻した時に交換前の状態を保つ", () => {
  const source =
    "fn main(){let mut bit=vec![0,5,0];bit.swap(1,2);let x=bit[1];bit[2]=6;}";
  const events = trace(source),
    s = structures(events, source)[0];
  const swap = events.find((e) => e.kind === "ArraySwap");
  expect(inspect(s, swap.step + 1).data).toEqual([0, 0, 5]);
  expect(inspect(s, swap.step).message).toContain("交換");
  expect(inspect(s, events.length).message).toContain("5 → 6");
  expect(inspect(s, swap.step - 1).data).toEqual([0, 5, 0]);
});
it("Union-Find の集合とセグメント木の値に交換を反映する", () => {
  const source =
    "fn main(){let mut parent=vec![0,0,2,2];let roots=2;parent.swap(1,3);let mut seg=vec![0,4,1,3];seg.swap(2,3);}";
  const events = trace(source),
    [uf, seg] = structures(events, source);
  expect(inspect(uf, events.length).groups.get(0)).toEqual([0, 3]);
  expect(inspect(seg, events.length).data).toEqual([0, 4, 3, 1]);
});
it("関数引数の更新を呼び出しごとに対応付ける", () => {
  const run = (n) =>
    trace(`fn f(mut x:i32)->i32 {x+=${n}; x}
    fn main(){println!("{}",f(0));}`);
  const diff = divergence(run(1), run(2));
  expect(diff?.target).toBe("x");
  expect([diff?.actual.value, diff?.reference.value]).toEqual(["1", "2"]);
  const swap = (i) =>
    trace(`fn f(mut a:Vec<i32>)->i32{a.swap(0,${i});a[0]}
    fn main(){let a=vec![5,6,7];println!("{}",f(a));}`);
  expect(divergence(swap(1), swap(2))?.target).toBe("a[0]");
});
it("BIT の再代入前後を巻き戻しても元の履歴を変更しない", () => {
  const source =
    "fn main(){let mut bit=vec![0;3];bit[1]=5;bit=vec![0;3];let x=bit[1];bit[2]=7;}";
  const events = trace(source);
  const t = structures(events, source)[0];
  const reset = events.find((e) => e.kind === "VariableChanged");
  expect(inspect(t, reset.step - 1).data).toEqual([0, 5, 0]);
  expect(inspect(t, events.length).data).toEqual([0, 0, 7]);
  expect(inspect(t, t.points.at(-2).step).data).toEqual([0, 0, 0]);
  expect(inspect(t, reset.step).data).toEqual([0, 0, 0]);
  expect(reset.value).toEqual([0, 0, 0]);
});
it("配列全体の置換後に集合と担当区間を再計算する", () => {
  const source =
    "fn main(){let mut parent=vec![0,0];let roots=1;parent=vec![0,1,2];let mut seg=vec![0;4];seg=vec![0;8];}";
  const events = trace(source),
    [uf, seg] = structures(events, source);
  expect(inspect(uf, events.length).groups.size).toBe(3);
  expect(inspect(seg, events.length).ranges[1]).toEqual([0, 4]);
});
it("WA で最初に異なるセルと両方の行へ対応付ける", async () => {
  const code = (n) =>
    "fn main(){let mut a=[1,2];\na[1]=a[0]+" + n + ';println!("{}",a[1]);}';
  const actual = trace(code(2)),
    ref = trace(code(3));
  expect(divergence(actual, actual)).toBeUndefined();
  let result;
  await runCases(
    code(2),
    [newCase(1, "")],
    () => true,
    (_, r) => {
      result = r;
    },
    async (src) => ({ Ok: src === code(2) ? actual : ref }),
    { reference: code(3) },
  );
  expect(result).toMatchObject({
    status: "WA",
    difference: {
      target: "a[1]",
      actual: { line: 2, value: "3" },
      reference: { line: 2, value: "4" },
    },
  });
});
it("別の変数に移した最小ヒープの最初の取り出しから頂点と経路を復元する", () => {
  const source = `use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    fn main() {
      let mut g=vec![vec![];2];
      g[1].push((0,7));
      let mut dist=vec![99;2];
      dist[1]=0;
      let mut seed=BinaryHeap::new();
      seed.push(Reverse((0,1)));
      let mut pq=seed;
      while let Some(Reverse((d,u)))=pq.pop() {
        for &(to,cost) in &g[u] { dist[to]=d+cost; }
      }
    }`;
  const events = trace(source);
  const graph = inputGraph("2 1\n1 0 7\n");
  const pop = events.find(
    (e) => e.kind === "VariableChanged" && e.name === "pq",
  );
  const at = (step) => searchPath(events, graph, step, 0, true, 0);
  expect(at(events.length).path).toEqual([1, 0]);
  expect(at(pop.step).picked).toEqual({ vertex: 1, cost: 0, step: pop.step });
  expect(at(pop.step - 1).heap).toEqual([{ vertex: 1, cost: 0 }]);
  expect(
    graphSteps(events, graph, true, 0).find((p) => p.step === pop.step)?.from,
  ).toBe(1);
  const heap = structures(events, source).find((s) => s.name === "pq");
  expect(inspect(heap, pop.step - 1).data).toEqual([0, 1]);
  expect(inspect(heap, pop.step).message).toContain("取り出し");
});
it("宣言時に設定した始点距離もヒープの親の検証に使う", () => {
  const graph = inputGraph("2 1\n0 1 7\n");
  const run = (init) => {
    const events = trace(`use std::cmp::Reverse;
      use std::collections::BinaryHeap;
      fn main() {
        let mut g=vec![vec![];2];
        g[0].push((1,7));
        let mut dist=vec![${init},99];
        let mut pq=BinaryHeap::new();
        pq.push(Reverse((0,0)));
        while let Some(Reverse((d,u)))=pq.pop() {
          for &(to,cost) in &g[u] { dist[to]=d+cost; }
        }
      }`);
    return searchPath(events, graph, events.length, 0, true, 1);
  };
  expect(run(0).path).toEqual([0, 1]);
  expect(run(5).path).toEqual([1]);
});
it("ヒープからの距離と更新先の min でも、辺の重みが一致するときだけ親を復元する", () => {
  const events = trace(`use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    fn main() {
      let mut g=vec![vec![];2];
      g[0].push((1,7));
      let mut dist=vec![99;2];
      dist[0]=0;
      let mut pq=BinaryHeap::new();
      pq.push(Reverse((0,0)));
      while let Some(Reverse((d,u)))=pq.pop() {
        for &(to,cost) in &g[u] {
          dist[to]=dist[to].min(d+cost);
        }
      }
    }`);
  const path = (stdin) =>
    searchPath(events, inputGraph(stdin), events.length, 0, true, 1).path;
  expect(path("2 1\n0 1 7\n")).toEqual([0, 1]);
  expect(path("2 1\n0 1 8\n")).toEqual([1]);
  expect(path("2 1\n1 0 7\n")).toEqual([1]);
});
it("更新先の古い距離だけを辺の重みとして扱わない", () => {
  const graph = inputGraph("2 1\n0 1 7\n");
  const events = trace(`use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    fn main() {
      let mut dist=vec![99,7];
      dist[0]=2;
      let mut pq=BinaryHeap::new();
      pq.push(Reverse((2,0)));
      while let Some(Reverse((d,u)))=pq.pop() {
        dist[1]=dist[1]+d;
      }
    }`);
  const end = searchPath(events, graph, events.length, 0, true, 1);
  expect(end.distance.get(1)).toBe(9);
  expect(end.path).toEqual([1]);
});
it("重み付きの辺でコストを頂点と誤認せず、ヒープと経路を巻き戻す", () => {
  const { source, stdin } = workExamples.find((x) =>
    x.title.includes("ヒープ"),
  );
  const events = trace(source, stdin),
    g = inputGraph(stdin);
  const end = searchPath(events, g, events.length, 0, false, 4);
  expect(end.path).toEqual([0, 2, 1, 3, 4]);
  expect(end.distance.get(4)).toBe(7);
  expect(end.closed.size).toBe(5);
  expect(end.heap).toHaveLength(0);
  const first = events.find((e) => e.layout === "minPairs");
  expect(searchPath(events, g, first.step, 0, false, 0).heap).toEqual([
    { cost: 0, vertex: 0 },
  ]);
  const moves = graphSteps(events, g, false, 0);
  expect(
    moves.filter(
      (m) =>
        events[m.step - 1].name === "g" && events[m.step - 1].index % 2 === 1,
    ),
  ).toEqual([]);
  expect(structures(events, source).some((t) => t.kind === "最小ヒープ")).toBe(
    true,
  );
});
it("DP の比較・同値・加算の区別", () => {
  const table = dpTables(
    trace(
      "fn main(){let mut dp=[[1,2],[2,0]];dp[1][1]=dp[0][1].min(dp[1][0]);dp[1][0]=dp[0][0].max(dp[1][1]);dp[0][0]=dp[1][0]+dp[0][1];}",
    ),
  )[0];
  expect(table.changes[0].explanation).toContain("同値");
  expect(table.changes[1].explanation).toContain("不採用");
  expect(table.changes[2].explanation).toContain("複数");
});
it("自作 Union-Find で統合と経路圧縮を区別", () => {
  const { source } = workExamples.find((x) => x.title.includes("Union-Find"));
  const events = trace(source);
  const uf = structures(events, source)[0];
  expect(uf.kind).toBe("Union-Find");
  const actions = uf.points
    .filter((p) => p.write)
    .map((p) => inspect(uf, p.step).message);
  expect(actions.filter((x) => x.includes("統合"))).toHaveLength(3);
  expect(actions.some((x) => x.includes("経路圧縮"))).toBe(true);
  expect(inspect(uf, events.length).groups.get(0)).toEqual([0, 1, 2, 3]);
});
it.each([
  ["segment", "セグメント木"],
  ["fenwick", "BIT"],
])("区間を自動推定 %s", (file, kind) => {
  const src = readFileSync("examples/" + file + ".rs", "utf8"),
    t = structures(trace(src), src).find((s) => s.kind === kind);
  expect(t.name).toBe("tree");
  expect(t.points.some((p) => p.write)).toBe(true);
  expect(t.points.some((p) => !p.write)).toBe(true);
  expect(coverage(kind, t.initial.length, kind === "BIT" ? 8 : 0)).toEqual([
    0, 8,
  ]);
});
it("生成制約と同じシードの再現性", () => {
  for (const kind of [
    "permutation",
    "unique",
    "weightedTree",
    "cycle",
    "graph",
    "tree",
    "weighted",
  ]) {
    for (const base of [0, 1]) {
      const s = makeInput(kind, 12, 13, base);
      expect(makeInput(kind, 12, 13, base)).toBe(s);
      expect(validGenerated(kind, s, base)).toBe(true);
    }
  }
  expect(validGenerated("unique", "2\n1 1", 1)).toBe(false);
  expect(validGenerated("graph", "4 3\n1 2\n2 3\n3 1", 1)).toBe(false);
});
it("計測候補の当てはまりを順位付け", () => {
  const ns = [2, 4, 8, 16, 32, 64];
  for (const [label, f] of [
    ["n", (x) => x],
    ["n log n", (x) => x * Math.log2(x)],
    ["n²", (x) => x * x],
  ]) {
    expect(fitsFor(ns, ns.map(f))[0].label).toBe(label);
  }
});

it("整数のペアをキューの一要素として記録し前後に移動できる", () => {
  const events = trace(`use std::collections::VecDeque;
 fn main(){
   let mut q=VecDeque::new();
   q.push_back((3,5));
   q.push_front((1,2));
   let (x,y)=q.pop_back().unwrap();
   println!("{x} {y}");
 }`);
  const steps = events.filter((e) => e.layout === "dequePairs");
  expect(steps).toHaveLength(3);
  const h = new History(events);
  const queue = (i) => h.at(steps[i].step).vars.find((v) => v.name === "q");
  expect(variableText(queue(2))).toBe("[(1, 2)]");
  expect(previousText(queue(2))).toBe("[(1, 2), (3, 5)]");
  expect(variableText(queue(0))).toBe("[(3, 5)]");
  expect(variableText(queue(1))).toBe("[(1, 2), (3, 5)]");
  expect(events.find((e) => e.kind === "Output").text).toBe("3 5");
});

it("print! の途中と行末、bool の更新を再生する", () => {
  const events = trace(
    'fn main(){let mut a=vec![vec![false;2];2];a[1][0]=true;print!("x");println!("{:03}",4);print!("y");}',
  );
  const h = new History(events);
  expect(
    variableText(h.at(events.length).vars.find((v) => v.name === "a")),
  ).toBe("[[false, false], [true, false]]");
  expect(stdout(events)).toBe("x004\ny");
  expect(outputStep(events, 1)).toBe(
    events.find((e) => e.kind === "Output" && e.text === "004").step,
  );
  expect(outputStep(events, 2)).toBe(
    events.find((e) => e.kind === "Output" && e.text === "y").step,
  );
});

it("3 要素のキューから Vec へ移すときもタプル境界を保持する", () => {
  const events = trace(
    "use std::collections::VecDeque;fn main(){let mut q=VecDeque::new();q.push_back((1,2,3));let mut v=Vec::new();if let Some((x,y,d))=q.pop_front(){v.push((x+d,y));}}",
  );
  const vars = new History(events).at(events.length).vars;
  expect(previousText(vars.find((v) => v.name === "q"))).toBe("[(1, 2, 3)]");
  expect(variableText(vars.find((v) => v.name === "v"))).toBe("[(4, 2)]");
});

it("大きな整数と小数を丸めず履歴に残す", () => {
  const events = trace(
    'fn main(){let inf=usize::MAX; let mut a=vec![inf;2];a[0]=inf-1;let f=0.25;println!("{f:.2}");}',
  );
  const vars = new History(events).at(events.length).vars;
  const v = vars.find((v) => v.name === "a");
  expect(variableText(v)).toBe("[18446744073709551614, 18446744073709551615]");
  expect(previousText(v)).toBe("[18446744073709551615, 18446744073709551615]");
  expect(vars.find((v) => v.name === "inf").type).toBe("int");
  expect(vars.find((v) => v.name === "f").type).toBe("f64");
});

it("BTreeSet のタプルを辞書順のまとまりで再生する", () => {
  const events = trace(`use std::collections::BTreeSet;
    fn main(){let mut s=BTreeSet::new();s.insert((2,4));s.insert((1,5));s.pop_first();}`);
  const history = new History(events);
  const changes = events.filter((e) => e.layout === "setPairs");
  expect(changes).toHaveLength(3);
  const at = (i) =>
    history.at(changes[i].step).vars.find((v) => v.name === "s");
  expect(variableText(at(2))).toBe("[(2, 4)]");
  expect(variableText(at(1))).toBe("[(1, 5), (2, 4)]");
  expect(at(1).type).toBe("BTreeSet<(int,int)>");
});

it("関数の引数でもタプル集合の型、参照元、移動先が分かる", () => {
  const events = trace(`use std::collections::BTreeSet;
    fn main(){
      fn change(t:&mut BTreeSet<(i32,i32)>){t.insert((2,3));}
      fn take(u:BTreeSet<(i32,i32)>)->usize{u.len()}
      let mut s=BTreeSet::from([(4,5)]);change(&mut s);let n=take(s);
    }`);
  const h = new History(events);
  const entry = events.find(
    (e) => e.kind === "FunctionEntered" && e.function === "change",
  );
  expect(entry.flow.args[0].borrow.name).toBe("s");
  expect(h.at(entry.step).vars[0].type).toBe("BTreeSet<(int,int)>");
  const s = h.at(events.length).vars.find((v) => v.name === "s");
  expect(s.movedTo).toBe("u");
  expect(variableText(s)).toBe("[(2, 3), (4, 5)]");
});

it("空の Vec に文字を追加した時点で文字表示へ切り替える", () => {
  const events = trace("fn main(){let mut v=vec![];v.push('猫');}");
  const step = events.find((e) => e.kind === "ArrayWrite").step;
  const history = new History(events);
  const after = history.at(step).vars.find((v) => v.name === "v");
  expect(after.type).toBe("Vec<char>");
  expect(variableText(after)).toContain("猫");
  expect(history.at(step - 1).vars.find((v) => v.name === "v").value).toEqual(
    [],
  );
});

it("文字配列の代入から再生と巻き戻しで文字型を保持する", () => {
  const events = trace(
    "fn main(){let mut v=vec![];v=vec!['猫'];v.push('犬');}",
  );
  const change = events.find((e) => e.kind === "VariableChanged");
  expect(change.layout).toBe("chars");
  const history = new History(events);
  const at = (step) => history.at(step).vars.find((v) => v.name === "v");
  expect(variableText(at(events.length))).toBe("['猫', '犬']");
  expect(at(change.step).type).toBe("Vec<char>");
  expect(variableText(at(change.step))).toContain("猫");
  expect(at(change.step - 1).value).toEqual([]);
});

it("空の Vec への insert で文字と真偽値を表示する", () => {
  const events = trace(
    "fn main(){let mut v=Vec::with_capacity(2);v.insert(0,'猫');let mut b=vec![];b.insert(0,true);}",
  );
  const vars = new History(events).at(events.length).vars;
  expect(variableText(vars.find((v) => v.name === "v"))).toContain("猫");
  expect(variableText(vars.find((v) => v.name === "b"))).toContain("true");
});

it.each([
  ["(Reverse(3),2)", "3"],
  ["Reverse(('猫',2))", "猫"],
])("最小ヒープの追加と取り出しを追う %s", (arg, key) => {
  const source = `use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(${arg});h.pop();}`;
  const events = trace(source);
  const heap = structures(events, source).find((t) => t.kind === "最小ヒープ");
  expect(heap?.points.map((p) => p.value)).toEqual([1, 0]);
  expect(inspect(heap, events.length).message).toContain("(" + key + ", 2)");
});
