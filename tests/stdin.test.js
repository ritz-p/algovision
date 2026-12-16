import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { inputExamples } from "../src/editor/inputExamples";
import { archive, verified } from "../src/studio/archive";
import { History } from "../src/playback/history";
import { causalPath } from "../src/playback/path";
function trace(source, stdin) {
  return JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      { input: JSON.stringify([source, stdin]), encoding: "utf8" },
    ),
  );
}
it.each(inputExamples)(
  "標準入力例 $title で配列の変化を追える",
  ({ source, stdin }) => {
    const result = trace(source, stdin);
    if (result.Err) throw Error(result.Err.message);
    expect(
      result.Ok.find((e) => e.kind === "ArrayCreated" && e.name === "a").value,
    ).toEqual([5, 3, 8, 1, 2]);
    expect(result.Ok.find((e) => e.kind === "Output").text).toBe(
      "[1, 2, 3, 5, 8]",
    );
  },
);
it("配列の先頭を追跡するときに後続の読み取りを含めない", () => {
  const { source, stdin } = inputExamples.find(
    (e) => e.title === "read_to_string",
  );
  const { Ok: events } = trace(source, stdin);
  const history = new History(events);
  const reads = events
    .filter((e) => e.kind === "VariableChanged" && e.name === "it")
    .map((e) => e.step);
  const { step } = events.find(
    (e) => e.kind === "ArrayCreated" && e.name === "a",
  );
  expect(reads).toHaveLength(6);
  const first = causalPath(history, [{ step, index: 0 }]);
  expect(first.points.filter((p) => reads.includes(p))).toEqual(
    reads.slice(0, 2),
  );
  const whole = causalPath(history, [{ step }]);
  expect(whole.points.filter((p) => reads.includes(p))).toEqual(reads);
});

it("入力付き履歴は同じデータで再検証し、改変と上限超過を拒否する", async () => {
  const { source, stdin } = inputExamples[2];
  const json = archive(source, trace(source, stdin).Ok, 0, true, stdin);
  expect((await verified(json, trace)).stdin).toBe(stdin);
  for (const input of ["2 4 5", 3, null, "あ".repeat(11000)])
    await expect(
      verified(JSON.stringify({ ...JSON.parse(json), stdin: input }), trace),
    ).rejects.toThrow();
});
