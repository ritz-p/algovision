import { expect, it } from "vitest";
import { parseBundle, serializeBundle } from "../src/editor/caseBundle";
import { scan } from "../src/editor/compatibility";
const cases = [
  { name: "空出力", stdin: "猫\n", expected: "", judge: true },
  { name: "二", stdin: "10", expected: "1", judge: false },
];
const settings = { mode: "numeric", epsilon: "0.001", fast: true };
it("round trips the problem, empty expectations and judge preferences", () => {
  const s = serializeBundle("例", cases, settings);
  expect(parseBundle(s)).toEqual({ problem: "例", items: cases, settings });
  for (const patch of [
    { items: new Array(33).fill(cases[0]) },
    { format: "wrong" },
    { settings: { ...settings, epsilon: "-1" } },
    { items: [{ ...cases[0], judge: "yes" }] },
  ])
    expect(() =>
      parseBundle(JSON.stringify({ ...JSON.parse(s), ...patch })),
    ).toThrow();
});
it("evaluates all input/output pairs separately with stable names", async () => {
  const files = Object.entries({
    "abc/a.rs": 'fn main(){println!("ok");}',
    "abc/a.cases/1.in": "x",
    "abc/a.cases/1.out": "ok",
    "abc/a.cases/2.in": "y",
    "abc/a.cases/2.out": "no",
  }).map(([path, t]) => ({ path, size: t.length, read: async () => t }));
  files.unshift({
    ...files[1],
    read: async () => {
      throw Error("obsolete");
    },
  });
  const report = await scan(files, async () => ({
    Ok: [{ kind: "Output", text: "ok" }],
  }));
  expect(report.rows.map((r) => [r.file, r.status])).toEqual([
    ["abc/a.rs #1", "出力一致"],
    ["abc/a.rs #2", "出力差"],
  ]);
});
