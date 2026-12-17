import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { labExamples } from "../src/editor/inputExamples";
import { History } from "../src/playback/history";
import { variableText } from "../src/playback/types";
import {
  compareOutput,
  newCase,
  runCases,
  stdout,
  inputIndex,
  currentRead,
  loadCases,
} from "../src/editor/inputLab";
import { inputGraph, graphLayout } from "../src/editor/inputGraph";
import { archive, verified } from "../src/studio/archive";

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
it("空出力・改行・空白・文字単位の差を判定する", () => {
  const check = (actual, expected) =>
    compareOutput(actual, { ...newCase(1), expected, judge: true });
  expect(check("", "").status).toBe("AC");
  expect(check("a\nb\n", "a\r\nb").status).toBe("AC");
  expect(check("a \n", "a").status).toBe("WA");
  expect(check("a\n\n", "a\n").status).toBe("WA");
  expect(check("a\n🐈x", "a\n🐈y").detail).toContain("2 行 2 列");
  expect(compareOutput("", newCase(1)).status).toBe("未判定");
});
it("順次実行は不正な入力の後でも続行できる", async () => {
  const results = [];
  const items = ["5", "-1", "abc", "2"].map((input, i) => ({
    ...newCase(i, input),
    judge: i !== 3,
    expected: "5",
  }));
  await runCases(
    'fn main(){input!{x:i32}println!("{}",x);}',
    items,
    () => true,
    (i, r) => (results[i] = r),
    run,
  );
  expect(results.map((r) => r.status)).toEqual(["AC", "WA", "RE", "未判定"]);
});
it("中断後に完了した結果を破棄する", async () => {
  let active = true;
  const report = vi.fn(),
    execute = vi.fn(async () => {
      active = false;
      return { Ok: [] };
    });
  await runCases("", [newCase(1), newCase(2)], () => active, report, execute);
  expect(execute).toHaveBeenCalledOnce();
  expect(report).not.toHaveBeenCalled();
});
it("教材別にケースを復元して破損したデータを無視する", () => {
  vi.stubGlobal("localStorage", {
    getItem: (k) => (k === "a" ? JSON.stringify([newCase(1, "a")]) : "bad"),
  });
  try {
    expect(loadCases("a", "x")[0].stdin).toBe("a");
    expect(loadCases("b", "x")[0].stdin).toBe("x");
  } finally {
    vi.unstubAllGlobals();
  }
});
it("木・重み・閉路・非連結・入力不整合を区別する", () => {
  const tree = inputGraph("4\n1 2\n1 3\n3 4");
  expect(tree.tree).toBe(true);
  expect(graphLayout(tree).points).toHaveLength(4);
  const g = inputGraph("3 3\n0 1 4\n1 2 6\n2 0 -1");
  expect(g.base).toBe(0);
  expect(g.tree).toBe(false);
  expect(g.edges[2].weight).toBe(-1);
  expect(inputGraph("4 3\n1 2\n2 3\n3 1").tree).toBe(false);
  for (const s of [
    "5\n5 3 8 1 2",
    "2 1\n1 3",
    "4 2\n1 2",
    "2\n1 1",
    "3 2\n0 1\n1 2 3",
    "4 1\n1 a",
  ])
    expect(inputGraph(s)).toBeUndefined();
});
it("入力のバイト範囲をUTF-16位置に変換し、逆再生と履歴復元で同じ値に戻る", async () => {
  const source = "fn main(){input!{x:String,y:String,z:String}}",
    stdin = "猫 🐈 猫";
  const events = run(source, stdin).Ok;
  const data = await verified(archive(source, events, 1, true, stdin), run);
  const index = inputIndex(stdin, data.events);
  expect(index.map((r) => stdin.slice(r.start, r.end))).toEqual([
    "猫",
    "🐈",
    "猫",
  ]);
  expect(currentRead(index, events.length)).toBe(index[2]);
  expect(currentRead(index, index[0].step)).toBe(index[0]);
  expect(currentRead(index, 0)).toBeUndefined();
  const old = events.map(({ input_span, ...e }) => e);
  expect(
    (await verified(archive(source, old, 1, true, stdin), run)).events,
  ).toEqual(events);
});
it.each(
  labExamples.map((ex, i) => [
    ex,
    ["25\n", "[2, 3, 2, 1, 1, 1]\n", "11\n0\n6\n", "東京\n大阪\n札幌\n"][i],
  ]),
)("追加の入力例 %o", ({ source, stdin }, expected) => {
  const result = run(source, stdin);
  if (result.Err) throw Error(result.Err.message);
  expect(stdout(result.Ok)).toBe(expected);
  const vars = new History(result.Ok).at(result.Ok.length).vars;
  const rows = vars.find((v) => v.rowOffsets);
  if (source.includes("cities"))
    expect(variableText(rows)).toBe('["東京", "大阪", "札幌"]');
  if (source.includes("rows"))
    expect(variableText(rows)).toBe("[[7, 4], [], [1, 2, 3]]");
});

it("WA となった出力から代入・ガード・入力を逆追跡し無関係な値を除く", async () => {
  const src = `fn main(){
  input!{n:i64}
  let unused=5;
  let mut ans=0;
  if n>1 { ans=n+3; }
  println!("start");
  println!("{ans}");
 }`;
  let result;
  await runCases(
    src,
    [{ ...newCase(1, "2"), judge: true, expected: "start\n7" }],
    () => true,
    (_, r) => (result = r),
    run,
  );
  expect(result.status).toBe("WA");
  const rows = result.causes.rows;
  expect(rows[0].step).toBe(result.step);
  expect(
    rows.some((row) => row.label.includes("ans") && row.label.includes("5")),
  ).toBe(true);
  expect(rows.some((row) => row.condition && row.line === 5)).toBe(true);
  expect(rows.some((row) => row.line === 2)).toBe(true);
  expect(rows.some((row) => row.line === 3)).toBe(false);
});
