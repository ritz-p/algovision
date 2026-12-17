import { execFileSync } from "node:child_process";
import { expect, it } from "vitest";
import { History } from "../src/playback/history";
import { rows } from "../src/explore/activity";
import { variableText, charText, cellText } from "../src/playback/types";
import { inputs, title } from "../src/inspector/flow";
import { destination } from "../src/editor/traceMaps";
import { inputIndex } from "../src/editor/inputLab";
import { detail } from "../src/playback/describe";
import { workExamples } from "../src/editor/workExamples";

function run(source, stdin = "") {
  const r = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      { input: JSON.stringify([source, stdin]), maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  expect(r.Err).toBeUndefined();
  return new History(r.Ok);
}
it("Chars と Bytes は同じ数値でも表示を区別する", () => {
  const h = run(
    `use proconio::{input,marker::{Chars,Bytes}};
 fn main(){input!{mut s:Chars,b:Bytes} let x=s[0];s[0]='猫';s.swap(0,1);}`,
    "01🌸 01",
  );
  const s = h.events.find((e) => e.name === "s" && e.kind === "ArrayCreated");
  expect(s.hint.fields.kind).toBe("Vec<char>");
  expect(s.hint.mode).toBe("cells");
  const target = { name: "s", scope: s.scope };
  expect(rows(h, target)[0].change).toBe("初期値 ['0', '1', '🌸']");
  expect(rows(h, { ...target, index: 0 }).map((r) => r.change)).toEqual([
    "初期値 0",
    "s[0] = 0",
    "0 → 猫",
    "猫 → 1",
  ]);
  expect(detail(s)).toBe("s = ['0', '1', '🌸']");
  expect(title(h, { step: s.step, index: 1 })).toBe("s[1] = 1");
  expect(detail(h.events.find((e) => e.kind === "ArrayRead"))).toBe("s[0] = 0");
  expect(detail(h.events.find((e) => e.kind === "ArrayWrite"))).toBe(
    "s[0] ← 猫",
  );
  const vs = h.at(h.events.length).vars;
  expect(variableText(vs.find((v) => v.name === "s"))).toBe(
    "['1', '猫', '🌸']",
  );
  expect(variableText(vs.find((v) => v.name === "b"))).toBe("[48, 49]");
  expect(cellText("Vec<int>", 49)).toBe(49);
  expect(charText(10)).toBe("\\n");
  expect(charText(0x110000)).toBe("�");
});
it("同名の変数は初期化の前後で別の型と値を保持する", () => {
  const h = run(
    `fn main(){let s=String::from("01");let s=s.chars().collect::<Vec<char>>();let s=(s[0]=='0') as usize;}`,
  );
  const ds = h.events.filter(
    (e) =>
      e.name === "s" && ["ArrayCreated", "VariableDeclared"].includes(e.kind),
  );
  expect(ds).toHaveLength(3);
  for (const i of [2, 0, 1, 2]) {
    const vs = h.at(ds[i].step).vars.filter((v) => v.name === "s");
    expect(vs).toHaveLength(1);
    expect(variableText(vs[0])).toBe(['"01"', "['0', '1']", "1"][i]);
  }
});
it("if 式で選択した配列は各要素の書き込みと分岐をたどる", () => {
  const h = run(`fn main(){
    let b=if true {let mut a=vec![0;2]; a[0]=10; a[1]=20; a} else {vec![0;2]};
  }`);
  const writes = h.events.filter((e) => e.kind === "ArrayWrite");
  const b = h.events.find((e) => e.kind === "ArrayCreated" && e.name === "b");
  for (const index of [0, 1]) {
    const origins = inputs(h, { step: b.step, index });
    expect(origins.map((o) => o.step)).toContain(writes[index].step);
    expect(origins.map((o) => o.step)).not.toContain(writes[1 - index].step);
    expect(origins).toHaveLength(2);
  }
});
it("文字行列と可変長の文字列配列で入力位置を行と列に対応付ける", () => {
  for (const stdin of ["01 猫犬", "0 猫犬"]) {
    const { events } = run("fn main(){input!{board:[Chars;2]}}", stdin);
    const ranges = inputIndex(stdin, events);
    const cell = (c) =>
      destination(stdin, events, ranges, stdin.indexOf(c))?.label;
    expect(cell("0")).toBe("board[0][0]");
    expect(cell("猫")).toBe("board[1][0]");
    expect(cell("犬")).toBe("board[1][1]");
  }
});
it("文字行列では列数と文字型を両方保持する", () => {
  const h = run(
    "fn main(){input!{board:[Chars;2]} let c=board[0][1];}",
    "01 猫犬",
  );
  const board = h.at(h.events.length).vars.find((v) => v.name === "board");
  expect(board.cols).toBe(2);
  expect(board.rowOffsets).toBeUndefined();
  expect(variableText(board)).toBe("[['0', '1'], ['猫', '犬']]");
  expect(rows(h, board).at(-1).change).toBe("board[0][1] = 1");
});
it("入力例の累積和で1の数を追える", () => {
  const { source, stdin } = workExamples.find(
    (e) => e.title === "Chars と累積和",
  );
  const h = run(source, stdin);
  expect(h.events.find((e) => e.kind === "Output").text).toBe("2");
  expect(h.at(h.events.length).vars.find((v) => v.name === "d").value).toEqual([
    0, 1, 1, 2, 2, 3,
  ]);
});
