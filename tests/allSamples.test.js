import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { samples, scratch } from "../src/samples";

it("すべての教材が Rust 実行器で最後まで動く", () => {
  const output = execFileSync(
    "cargo",
    [
      "build",
      "--locked",
      "-p",
      "rust-engine",
      "--example",
      "trace",
      "--message-format=json",
    ],
    { encoding: "utf8" },
  );
  const bin = output
    .trim()
    .split("\n")
    .map((line) => JSON.parse(line))
    .find(
      (entry) => entry.target?.name === "trace" && entry.executable,
    ).executable;
  const lessons = samples.filter((_, i) => i !== scratch);
  expect(lessons.length).toBeGreaterThanOrEqual(170);
  for (const lesson of lessons) {
    const result = JSON.parse(
      execFileSync(bin, ["--recorded"], {
        input: lesson.source,
        maxBuffer: 64 * 1024 * 1024,
      }),
    );
    expect(result.Err?.message, lesson.file).toBeUndefined();
    expect(result.Ok.at(-1).kind, lesson.file).toBe("ExecutionFinished");
  }
}, 120000);
