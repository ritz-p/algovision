import { title as originTitle } from "../src/inspector/flow";
import { variableText, previousText } from "../src/playback/types";
import { countAt } from "../src/playback/calls";
import { stops } from "../src/playback/focus";
import { describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { History, apply, duration } from "../src/playback/history";
import { samples } from "../src/samples";
import { detail } from "../src/playback/describe";

function execute(input) {
  const json = execFileSync(
    "cargo",
    ["run", "-q", "-p", "rust-engine", "--example", "trace"],
    { input, encoding: "utf8" },
  );
  return JSON.parse(json);
}
describe("実エンジンと履歴の整合性", () => {
  it("比較と交換の行を復元して巻き戻し後も同じ結果を返す", () => {
    const events = execute(samples[0].source);
    const h = new History(events);
    const first = events.find((e) => e.kind === "Comparison");
    expect(first.line).toBe(6);
    expect(detail(first)).toContain("arr[0] > arr[1]");
    const swap = events.find((e) => e.kind === "ArraySwap");
    expect(swap.line).toBe(7);
    expect(h.at(swap.step).vars[0].value).toEqual([3, 5, 8, 1, 2]);
    expect(h.at(swap.step).vars[0].previous).toEqual([5, 3, 8, 1, 2]);
    expect(h.at(swap.step).vars[0].keys).toEqual([1, 0, 2, 3, 4]);
    expect(events[h.line(swap.step, -1) - 1].line).toBe(6);
    const last = h.at(events.length);
    expect(last).toMatchObject({
      comparisons: 10,
      swaps: 7,
      vars: [{ name: "arr", value: [1, 2, 3, 5, 8] }],
    });
    expect(events[last.outputs[0]].text).toBe("[1, 2, 3, 5, 8]");
    for (let i = events.length; i >= 0; i--) {
      const s = h.at(i);
      events.slice(i).forEach((e) => apply(s, e));
      expect(s).toEqual(last);
    }
  }, 60000);
  it("複数の保存地点を越えたランダムシーク", () => {
    const events = execute(
      samples[0].source.replace("5, 3, 8, 1, 2", "9,8,7,6,5,4,3,2,1"),
    );
    const h = new History(events);
    expect(events.length).toBeGreaterThan(256);
    for (const n of [256, 13, 130, 128, 127, 0, events.length, 253]) {
      const s = h.at(0);
      events.slice(0, n).forEach((e) => apply(s, e));
      expect(h.at(n)).toEqual(s);
    }
  });
  it("読み書きとスコープを復元", () => {
    const h = new History(
      execute(
        "fn main(){let mut a=vec![];a.push(-2);a.push(1);a[1]=0;a.pop();if true {let b=3;}}",
      ),
    );
    const s = h.at(h.events.length);
    expect(s.vars).toMatchObject([
      { name: "a", value: [-2], previous: [-2, 0] },
    ]);
    expect(s.writes).toBe(4);
  });
  it("再生速度を反映する", () => {
    expect(duration({ kind: "ArraySwap" }, 2)).toBe(
      duration({ kind: "ArraySwap" }, 1) / 2,
    );
    expect(duration(undefined, 0)).toBe(0);
  });
});
describe("呼び出しの再生", () => {
  it("全呼び出しの位置と親を保持し、未来の呼び出しを除外する", () => {
    const h = new History(
      execute(samples.find((s) => s.file === "fibonacci.rs").source),
    );
    const { nodes, recursive, maxDepth, columns } = h.tree;
    expect(recursive).toBe(true);
    expect(nodes).toHaveLength(15);
    expect([maxDepth, columns]).toEqual([5, 8]);
    expect(nodes[0].children.map((n) => n.entry.args[0][1])).toEqual([4, 3]);
    expect(nodes[0].exit.result).toBe(5);
    const points = stops(h.events, undefined, true);
    expect(points).toHaveLength(32);
    nodes.forEach(({ entry, exit, depth }, i) => {
      expect(countAt(nodes, entry.step - 1)).toBe(i);
      expect(countAt(nodes, entry.step)).toBe(i + 1);
      expect(h.at(entry.step).calls).toHaveLength(depth);
      expect(h.at(exit.step).calls).toHaveLength(depth - 1);
      expect(points).toContain(entry.step);
      expect(points).toContain(exit.step);
    });
  });
  it("巻き戻し中の引数と同名の変数を復元し、配列の履歴を壊さない", () => {
    const h = new History(
      execute(samples.find((s) => s.file === "merge_sort.rs").source),
    );
    const { nodes } = h.tree;
    expect(nodes[0].exit.result).toEqual([1, 2, 3, 4, 5, 6, 7]);
    expect(nodes[0].entry.args[0][1]).toEqual([4, 2, 6, 1, 3, 7, 5]);
    const child = nodes[0].children[1];
    expect(h.at(child.entry.step).vars.map((v) => v.value)).toEqual([
      [1, 3, 7, 5],
    ]);
    expect(h.at(child.exit.step).vars).toEqual(h.at(child.entry.step - 1).vars);
    for (const n of [
      h.events.length,
      129,
      child.entry.step,
      256,
      55,
      child.exit.step,
      128,
      129,
    ]) {
      const initial = h.at(0);
      h.events.slice(0, n).forEach((e) => apply(initial, e));
      expect(h.at(n)).toEqual(initial);
    }
  });
  it("連続呼び出しと相互再帰を区別する", () => {
    const ordinary = new History(
      execute("fn foo(n:i32)->i32{n+1}fn main(){let x=foo(foo(0));}"),
    );
    expect(ordinary.tree.recursive).toBe(false);
    expect(ordinary.tree.automatic).toBe(true);
    expect(ordinary.tree.maxDepth).toBe(1);
    const mutual = new History(
      execute(
        "fn foo(n:i32){if n>0{bar(n-1);}} fn bar(n:i32){foo(n);} fn main(){foo(1);}",
      ),
    );
    expect(mutual.tree.recursive).toBe(true);
    expect(mutual.tree.maxDepth).toBe(3);
  });
});

describe("関数の二次元配列", () => {
  it("行列の列数と各セルの由来を引数に引き継ぐ", () => {
    const events = execute(
      `fn f(g:&Vec<Vec<usize>>)->usize{g[1][0]}fn main(){let a=vec![vec![1,2],vec![3,4]];println!("{}",f(&a));}`,
    );
    const h = new History(events);
    const entry = events.find((e) => e.kind === "FunctionEntered");
    const g = h.at(entry.step).vars[0];
    expect(g).toMatchObject({
      name: "g",
      value: [1, 2, 3, 4],
      cols: 2,
      keys: [0, 1, 2, 3],
    });
    expect(g.cells[2]).toEqual({ step: entry.step, arg: 0, index: 2 });
    expect(variableText(g)).toBe("[[1, 2], [3, 4]]");
    expect(detail(entry)).not.toContain("[object Object]");
    expect(h.at(events.length).vars[0].name).toBe("a");
    expect(h.at(entry.step).vars[0]).toEqual(g);
  });
  it("戻り値の空行と更新前の真偽値の行を復元する", () => {
    const events = execute(
      `fn make()->Vec<Vec<bool>>{vec![vec![];2]}fn main(){let mut g=make();g[1].push(true);println!("{g:?}");}`,
    );
    const h = new History(events);
    const created = events.find(
      (e) => e.kind === "ArrayCreated" && e.name === "g",
    );
    const end = h.at(events.length).vars[0];
    expect(variableText(end)).toBe("[[], [true]]");
    expect(previousText(end)).toBe("[[], []]");
    expect(variableText(h.at(created.step).vars[0])).toBe("[[], []]");
  });
  it("可変参照引数の空行と書き戻し後の型を保持する", () => {
    const events = execute(
      `fn mark(g:&mut Vec<Vec<bool>>){g[1].push(true);}fn main(){let mut g=vec![vec![];2];mark(&mut g);println!("{g:?}");}`,
    );
    const h = new History(events);
    const entry = events.find((e) => e.kind === "FunctionEntered");
    expect(variableText(h.at(entry.step).vars[0])).toBe("[[], []]");
    expect(variableText(h.at(events.length).vars[0])).toBe("[[], [true]]");
  });
});

describe("関数から可変参照を書き戻すときの再生", () => {
  it("行列の列数とセルの由来を更新し、次の代入と巻き戻しに使う", () => {
    const events = execute(
      `fn mark(g:&mut Vec<Vec<usize>>){g[0][0]=7;}fn main(){let mut g=vec![vec![1,2],vec![3,4]];mark(&mut g);g[1][1]=9;println!("{g:?}");}`,
    );
    const h = new History(events);
    const write = events.find(
      (e) => e.kind === "VariableChanged" && e.name === "g",
    );
    const g = h.at(write.step).vars[0];
    expect(g).toMatchObject({
      name: "g",
      value: [7, 2, 3, 4],
      cols: 2,
      keys: [0, 1, 2, 3],
    });
    expect(g.cells).toEqual(
      [0, 1, 2, 3].map((index) => ({ step: write.step, index })),
    );
    expect(previousText(g)).toBe("[[1, 2], [3, 4]]");
    expect(originTitle(h, { step: write.step, index: 3 })).toBe("g[1][1] = 4");
    expect(variableText(g)).toBe("[[7, 2], [3, 4]]");
    expect(variableText(h.at(events.length).vars[0])).toBe("[[7, 2], [3, 9]]");
    expect(h.at(write.step).vars[0]).toEqual(g);
  });
  it("空のベクタから推論した真偽値の型を呼び出し元に引き継ぐ", () => {
    const events = execute(
      `fn add(v:&mut Vec<bool>){v.push(true);}fn main(){let mut v=vec![];add(&mut v);v.push(false);println!("{v:?}");}`,
    );
    const h = new History(events);
    const write = events.find(
      (e) => e.kind === "VariableChanged" && e.name === "v",
    );
    expect(h.at(write.step).vars[0].type).toBe("Vec<bool>");
    expect(detail(write)).toBe("v = [true]");
    expect(originTitle(h, { step: write.step, index: 0 })).toBe("v[0] = true");
    expect(variableText(h.at(events.length).vars[0])).toBe("[true, false]");
    expect(variableText(h.at(write.step).vars[0])).toBe("[true]");
  });
  it("真偽値の行列を一次元ベクタと区別する", () => {
    const events = execute(
      `fn mark(g:&mut Vec<Vec<bool>>){g[0][1]=true;}fn main(){let mut g=vec![vec![false,false],vec![false,false]];mark(&mut g);println!("{g:?}");}`,
    );
    const h = new History(events);
    const g = h.at(events.length).vars[0];
    expect(g.type).toBe("Vec<Vec<bool>>");
    expect(variableText(g)).toBe("[[false, true], [false, false]]");
  });
});

it("文字の Option の型と値を宣言・代入・巻き戻しで復元する", () => {
  const events = execute(String.raw`fn main(){
    let mut opt="猫".chars().nth(0);
    let empty="".chars().nth(0);
    let number=Some(29483);
    let letters=vec!['a','猫'];
    let found=letters.iter().find(|&&c|c=='猫');
    opt=None;
    opt=Some('🦀');
  }`);
  const h = new History(events);
  const changes = events.filter((e) => e.name === "opt");
  const read = (step, name) => h.at(step).vars.find((v) => v.name === name);
  const last = changes[2].step;
  expect(read(last, "opt")).toMatchObject({
    type: "Option<char>",
    value: "Some('🦀')",
    previous: "None",
  });
  expect(read(last, "found")).toMatchObject({
    type: "Option<&char>",
    value: "Some('猫')",
  });
  expect(read(last, "empty")).toMatchObject({
    type: "Option<char>",
    value: "None",
  });
  expect(read(last, "number")).toMatchObject({
    type: "Option<int>",
    value: "Some(29483)",
  });
  expect(read(changes[1].step, "opt")).toMatchObject({
    type: "Option<char>",
    value: "None",
    previous: "Some('猫')",
  });
  expect(read(changes[0].step, "opt")).toMatchObject({
    type: "Option<char>",
    value: "Some('猫')",
  });
});

it("同名の変数があっても参照先のマップだけを更新する", () => {
  const events = execute(
    'use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,10);let v=m.get_mut(&1).unwrap();{let m=0;*v+=1;println!("{m}");}println!("{}",m[&1]);}',
  );
  const h = new History(events);
  const first = events.find((e) => e.kind === "Output");
  const maps = h.at(first.step).vars.filter((v) => v.name === "m");
  expect(maps.map((v) => v.value)).toEqual([[1, 11], 0]);
});

it("三次元の真偽値とソートした文字列の型を復元する", () => {
  const events = execute(
    "fn main(){let mut a=vec![vec![vec![false;2];2];2];a[0][0][0]=true;}",
  );
  const a = new History(events).at(events.length).vars[0];
  expect(a.type).toBe("Vec<Vec<Vec<bool>>>");
  expect(variableText(a)).toContain("true");
  const out = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      {
        input: JSON.stringify([
          "use proconio::input;fn main(){input!{mut s:[String;2]}s.sort();}",
          "b a",
        ]),
        encoding: "utf8",
      },
    ),
  ).Ok;
  const v = new History(out).at(out.length).vars[0];
  expect(v.type).toBe("Vec<String>");
  expect(variableText(v)).toBe('["a", "b"]');
});

it("矩形から可変長になっても直前の列数で表示する", () => {
  const events = execute(
    "fn main(){let mut rows=vec![vec![1,2],vec![3,4]];rows[0].pop();}",
  );
  const h = new History(events);
  const after = h.at(events.length).vars[0];
  expect(variableText(after)).toBe("[[1], [3, 4]]");
  expect(previousText(after)).toBe("[[1, 2], [3, 4]]");
});
