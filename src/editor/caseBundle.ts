import type { TestCase } from "./inputLab";
import { maxCaseInput, maxCaseOutput } from "./caseStorage";
export type Settings = {
  mode: "exact" | "words" | "numeric";
  epsilon: string;
  fast: boolean;
};
export const bundleLimit = 192 * 1024 * 1024;
export function parseBundle(raw: string) {
  const obj = JSON.parse(raw);
  const size = (s: string) => new TextEncoder().encode(s).length;
  if (
    obj?.format !== "algovision-cases-v1" ||
    typeof obj.problem !== "string" ||
    obj.problem.length > 64 ||
    !Array.isArray(obj.items) ||
    obj.items.length < 1 ||
    obj.items.length > 32
  )
    throw Error("テストケース JSON の形式または件数が不正です");
  const { mode, epsilon, fast } = obj.settings ?? {};
  if (
    !["exact", "words", "numeric"].includes(mode) ||
    typeof fast !== "boolean" ||
    typeof epsilon !== "string" ||
    !epsilon.trim() ||
    !Number.isFinite(+epsilon) ||
    +epsilon < 0
  )
    throw Error("比較設定が不正です");
  const items: TestCase[] = obj.items.map((v: TestCase) => {
    if (
      !v ||
      typeof v.name !== "string" ||
      v.name.length > 1024 ||
      typeof v.judge !== "boolean" ||
      typeof v.stdin !== "string" ||
      typeof v.expected !== "string" ||
      size(v.stdin) > maxCaseInput ||
      size(v.expected) > maxCaseOutput
    )
      throw Error("ケースの形式またはサイズが不正です");
    return {
      name: v.name,
      stdin: v.stdin,
      expected: v.expected,
      judge: v.judge,
    };
  });
  return {
    problem: obj.problem as string,
    items,
    settings: { mode, epsilon, fast } as Settings,
  };
}
export function serializeBundle(
  problem: string,
  items: TestCase[],
  settings: Settings,
) {
  const data = JSON.stringify({
    format: "algovision-cases-v1",
    problem,
    items,
    settings,
  });
  if (new TextEncoder().encode(data).length > bundleLimit)
    throw Error("JSON は 192 MiB までです");
  parseBundle(data);
  return data;
}
