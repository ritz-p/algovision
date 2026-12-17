import { maxCaseInput, maxCaseOutput } from "./caseStorage";
import type { Result, TestCase } from "./inputLab";
export async function importPairs(
  files: File[],
  space: number,
): Promise<TestCase[]> {
  const pairs = new Map<string, { input?: File; output?: File }>();
  for (const file of files) {
    const parts = /^(.+)\.(in|out)(?:\.txt)?$/i.exec(file.name);
    if (!parts)
      throw Error(
        "同名の .in と .out を選んでください（.in.txt と .out.txt も可）",
      );
    const [, stem, ext] = parts;
    const key = ext.toLowerCase() === "in" ? "input" : "output";
    const pair = pairs.get(stem) ?? {};
    if (pair[key]) throw Error(file.name + " が重複しています");
    if (file.size > (key === "input" ? maxCaseInput : maxCaseOutput))
      throw Error(file.name + " が上限を超えています");
    pair[key] = file;
    pairs.set(stem, pair);
  }
  if (pairs.size > space)
    throw Error("空きは " + space + " 件です。登録上限は 32 件です");
  const read = async (f: File) =>
    new TextDecoder("utf-8", { fatal: true }).decode(await f.arrayBuffer());
  const items: TestCase[] = [];
  for (const [name, { input, output }] of [...pairs].sort(([a], [b]) =>
    a.localeCompare(b, "ja", { numeric: true }),
  )) {
    if (!input) throw Error(name + ".in がありません");
    items.push({
      name,
      stdin: await read(input),
      expected: output ? await read(output) : "",
      judge: !!output,
    });
  }
  return items;
}
export function failed(r?: Result) {
  return r?.status === "WA" || r?.status === "RE";
}
// Retain the retry selection, not the input, output or trace, after closing
// the dialog to edit a solution.
export const retrySets = new Map<
  string,
  {
    indices: number[];
    mode: "exact" | "numeric" | "words";
    epsilon: string;
    reference: boolean;
    fast: boolean;
  }
>();
export function retryIndices(
  results: (Result | undefined)[],
  previous: number[],
) {
  return [
    ...new Set([
      ...previous.filter((i) => !results[i]),
      ...results.flatMap((r, i) => (failed(r) ? [i] : [])),
    ]),
  ].sort((a, b) => a - b);
}
