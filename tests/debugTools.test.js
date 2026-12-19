import { test, expect } from "vitest";
import {
  classify,
  summary,
  differences,
  scan,
} from "../src/editor/compatibility";
import { importPairs, retryIndices } from "../src/editor/caseFiles";
import {
  destination,
  editable,
  statement,
  firstDifference,
  comparisonReady,
  cellLabel,
} from "../src/playback/stepping";

const data = (path, value) => ({
  path,
  size: value.length,
  read: async () => value,
});
test("offline scan skips generated sources, excludes templates and checks provided I/O", async () => {
  const inputs = [];
  const report = await scan(
    [
      data("a.rs", "fn main() {}"),
      data("z/b.rs", "test"),
      data("z/b.in", "\uFEFF42"),
      data("z/b.out", "1\r\n2\r\n"),
      data("c.rs", "diff"),
      data("c.out", "0"),
      data("target/x.rs", "skip"),
      data("d.rs", "unsupported"),
    ],
    async (source, input) => {
      inputs.push(input);
      if (source === "unsupported")
        return { Err: { message: "未対応の構文", line: 1, column: 1 } };
      return { Ok: ["1", "2"].map((text) => ({ kind: "Output", text })) };
    },
  );
  expect(inputs).toEqual(["", "", "42"]);
  expect(report.rows.map((r) => r.status)).toEqual([
    "空のひな形",
    "出力差",
    "未対応",
    "出力一致",
  ]);
  expect(summary(report.rows)).toMatchObject({
    total: 3,
    completed: 2,
    rate: "66.7%",
    withInput: 1,
    inputCompleted: 1,
  });
});
test("compare only unchanged code, stdin and expectations", async () => {
  const run = (value, output) =>
    scan(
      [
        data("one.rs", "source"),
        data("one.in", value),
        data("one.out", output),
      ],
      async () => ({ Ok: [] }),
    );
  const original = await run("1", "a");
  expect(differences(await run("1", "a"), original)[0].previous).toBe("出力差");
  expect(
    differences(await run("2", "a"), original)[0].previous,
  ).toBeUndefined();
  expect(
    differences(await run("1", "b"), original)[0].previous,
  ).toBeUndefined();
});
test("input errors are distinct from limits, unsupported features and infrastructure failures", async () => {
  expect(classify("標準入力が不足")).toBe("入力要確認");
  expect(classify("標準入力は32 KiB以内")).toBe("上限");
  const files = [data("a.rs", "text"), data("b.rs", "x".repeat(32769))];
  const broken = async () => {
    throw Error("worker");
  };
  expect((await scan(files, broken)).rows.map((r) => r.status)).toEqual([
    "検査失敗",
    "上限",
  ]);
  await expect(scan(files, broken, undefined, () => false)).rejects.toThrow(
    /中止/,
  );
});
const file = (path, content = "") => new File([content], path);
test("case import pairs by numeric name and distinguishes empty and absent expected output", async () => {
  expect(
    await importPairs(
      [file("10.in"), file("2.out.txt"), file("2.in.txt", "input")],
      2,
    ),
  ).toEqual([
    { name: "2", stdin: "input", expected: "", judge: true },
    { name: "10", stdin: "", expected: "", judge: false },
  ]);
});
test("reject ambiguous, invalid and oversized batches", async () => {
  await expect(importPairs([file("a.out")], 1)).rejects.toThrow(/ありません/);
  await expect(
    importPairs([file("a.in"), file("a.in.txt")], 1),
  ).rejects.toThrow(/重複/);
  await expect(importPairs([file("a.in")], 0)).rejects.toThrow(/32/);
  await expect(
    importPairs([file("a.in", new Uint8Array([255]))], 1),
  ).rejects.toThrow();
  await expect(
    importPairs([file("a.out", "x".repeat(1048577))], 1),
  ).rejects.toThrow(/上限/);
});
test("retry only failures, including unfinished retries after interruption", () => {
  expect(
    retryIndices(
      [
        { status: "AC" },
        { status: "WA" },
        undefined,
        { status: "RE" },
        { status: "未判定" },
      ],
      [0, 1, 2],
    ),
  ).toEqual([1, 2, 3]);
});
const trace = [
  1,
  "FunctionEntered",
  1,
  "FunctionEntered",
  1,
  "FunctionReturned",
  2,
  "FunctionReturned",
  3,
].map((x, i) => ({
  step: i + 1,
  kind: typeof x === "string" ? x : "LineExecuted",
  line: x,
}));
test("step into, over and out track recursive frames", () => {
  expect(destination(trace, 1, "into")).toBe(3);
  expect(destination(trace, 1, "over")).toBe(9);
  expect(destination(trace, 3, "over")).toBe(7);
  expect(destination(trace, 3, "out")).toBe(8);
  expect(destination(trace, 1, "out")).toBeUndefined();
  expect(destination(trace, 1, "cursor", 1)).toBe(3);
  expect(destination(trace, 5, "cursor", 1)).toBeUndefined();
  expect(statement(trace, 2)).toBe(3);
  expect(statement(trace, 3)).toBe(3);
});
test("only visible bindings and supported array elements are editable", () => {
  const items = [
    { name: "a", value: 1 },
    { name: "a", value: false },
    { name: "v", value: [1], type: "Vec<int>" },
    { name: "old", value: 3, movedTo: "x" },
    { name: "x", value: [1], type: "Vec<char>" },
  ];
  expect(editable(items)).toEqual([items[1], items[2], items[4]]);
});

test("print! の CRLF は末尾改行を外す前に正規化する", async () => {
  const report = await scan(
    [data("a.rs", "test"), data("a.out", "x\r\n")],
    async () => ({ Ok: [{ kind: "Output", layout: "inline", text: "x\r\n" }] }),
  );
  expect(report.rows[0].status).toBe("出力一致");
});

test("reverse over skips completed recursive calls and out finds the caller", () => {
  expect(destination(trace, 9, "backOver")).toBe(1);
  expect(destination(trace, 7, "backOver")).toBe(3);
  expect(destination(trace, 5, "backOut")).toBe(3);
  expect(destination(trace, 9, "backOut")).toBeUndefined();
  expect(
    destination(
      [true, false, true].map((result, i) => ({
        kind: "ConditionEvaluated",
        result,
        step: i + 1,
      })),
      3,
      "previousTrue",
    ),
  ).toBe(1);
});
test("replay comparison ignores moved lines but detects writes and shorter runs", () => {
  const a = [{ kind: "VariableChanged", value: 1, line: 1 }];
  expect(firstDifference(a, [{ ...a[0], line: 9 }])).toBeUndefined();
  expect(firstDifference(a, [{ ...a[0], value: 2 }])).toBe(0);
  expect(firstDifference(a, [...a, ...a])).toBe(1);
  expect(cellLabel({ type: "HashMap", value: [22, 4] }, 1)).toBe("[22]");
  expect(cellLabel({ type: "2 × 2", cols: 2, value: [1, 2, 3, 4] }, 2)).toBe(
    "[1][0]",
  );
});

test("empty failed reruns have a difference immediately, cleared runs wait", () => {
  expect(comparisonReady(0)).toBe(false);
  expect(comparisonReady(0, "syntax")).toBe(true);
  expect(firstDifference(trace, [])).toBe(0);
});
