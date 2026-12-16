import type { Event } from "../playback/types";
import { execute } from "../engine";

export const maxBytes = 32768;
export const byteLength = (s: string) => new TextEncoder().encode(s).length;
export type TestCase = {
  name: string;
  stdin: string;
  expected: string;
  judge: boolean;
};
export const newCase = (i: number, stdin = ""): TestCase => ({
  name: "ケース " + i,
  stdin,
  expected: "",
  judge: false,
});
export type Result = {
  status: "AC" | "WA" | "RE" | "未判定";
  actual: string;
  detail?: string;
};

export function compareOutput(actual: string, item: TestCase): Result {
  if (!item.judge) return { status: "未判定", actual };
  const lines = (s: string) =>
    s.replace(/\r\n?/g, "\n").replace(/\n$/, "").split("\n");
  const got = lines(actual),
    wanted = lines(item.expected);
  for (let i = 0; i < Math.max(got.length, wanted.length); i++) {
    if (got[i] !== wanted[i]) {
      const a = Array.from(got[i] ?? ""),
        b = Array.from(wanted[i] ?? "");
      let j = 0;
      while (j < a.length && a[j] === b[j]) j++;
      if (got[i] === undefined || wanted[i] === undefined)
        return {
          status: "WA",
          actual,
          detail:
            i +
            1 +
            " 行目の出力が" +
            (got[i] === undefined ? "ありません" : "余分です"),
        };
      const repr = (x: string | undefined) =>
        x === undefined ? "行末" : JSON.stringify(x);
      return {
        status: "WA",
        actual,
        detail: `${i + 1} 行 ${j + 1} 列　期待 ${repr(b[j])} ／ 実際 ${repr(a[j])}`,
      };
    }
  }
  return { status: "AC", actual };
}
export function stdout(events: Event[]) {
  return events.map((e) => (e.kind === "Output" ? e.text + "\n" : "")).join("");
}
export async function runCases(
  source: string,
  items: TestCase[],
  alive: () => boolean,
  report: (i: number, r: Result) => void,
  run = execute,
) {
  for (const [i, item] of items.entries()) {
    if (!alive()) break;
    let result: Result;
    try {
      const trace = await run(source, item.stdin);
      result =
        "Err" in trace
          ? {
              status: "RE",
              actual: stdout(trace.Err.history ?? []),
              detail: trace.Err.line + " 行　" + trace.Err.message,
            }
          : compareOutput(stdout(trace.Ok), item);
    } catch (e) {
      result = { status: "RE", actual: "", detail: String(e) };
    }
    if (!alive()) break;
    report(i, result);
  }
}

export function loadCases(key: string, stdin: string) {
  try {
    const items: unknown = JSON.parse(localStorage.getItem(key) ?? "null");
    if (
      Array.isArray(items) &&
      items.length > 0 &&
      items.length <= 32 &&
      items.every(
        (c) =>
          c &&
          typeof c.name === "string" &&
          typeof c.stdin === "string" &&
          typeof c.expected === "string" &&
          typeof c.judge === "boolean",
      )
    )
      return items as TestCase[];
  } catch {
    /* Storage can be disabled. */
  }
  return [newCase(1, stdin)];
}
export function inputIndex(stdin: string, events: Event[]) {
  const offsets = new Uint32Array(byteLength(stdin) + 1);
  let bytes = 0,
    units = 0;
  for (const ch of stdin) {
    const code = ch.codePointAt(0)!;
    bytes += code < 128 ? 1 : code < 2048 ? 2 : code < 65536 ? 3 : 4;
    units += ch.length;
    offsets[bytes] = units;
  }
  const reads: { start: number; end: number; step: number; ordinal: number }[] =
    [];
  for (const e of events) {
    if (!e.input_span) continue;
    const [a, b] = e.input_span;
    if (a < b && b <= bytes)
      reads.push({
        start: offsets[a],
        end: offsets[b],
        step: e.step,
        ordinal: reads.length + 1,
      });
  }
  return reads;
}
export function currentRead(
  reads: ReturnType<typeof inputIndex>,
  step: number,
) {
  let lo = 0,
    hi = reads.length;
  while (lo < hi) {
    const m = (lo + hi) >>> 1;
    if (reads[m].step <= step) lo = m + 1;
    else hi = m;
  }
  return reads[lo - 1];
}
