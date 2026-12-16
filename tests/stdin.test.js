import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { inputExamples } from "../src/editor/inputExamples";
import { archive, verified } from "../src/studio/archive";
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
it("入力付き履歴は同じデータで再検証し、改変と上限超過を拒否する", async () => {
  const { source, stdin } = inputExamples[2];
  const json = archive(source, trace(source, stdin).Ok, 0, true, stdin);
  expect((await verified(json, trace)).stdin).toBe(stdin);
  for (const input of ["2 4 5", 3, null, "あ".repeat(11000)])
    await expect(
      verified(JSON.stringify({ ...JSON.parse(json), stdin: input }), trace),
    ).rejects.toThrow();
});
