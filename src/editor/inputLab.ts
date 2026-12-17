import { causes } from "./causes";
import type { Event } from "../playback/types";
import { execute } from "../engine";
import { divergence, type Difference } from "./divergence";
import { profile } from "./scale";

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
  causes?: ReturnType<typeof causes>;
  difference?: Difference;
  status: "AC" | "WA" | "RE" | "未判定";
  actual: string;
  detail?: string;
  mismatchLine?: number;
  step?: number;
  missing?: boolean;
  reference?: string;
};
export type CompareOptions = {
  fast?: boolean;
  mode?: "exact" | "words" | "numeric";
  tolerance?: number;
  reference?: string;
};

function words(
  actual: string,
  expected: string,
  options: CompareOptions,
): Result {
  const tokenize = (s: string) =>
    Array.from(s.replace(/\r\n?/g, "\n").matchAll(/\S+/gu));
  const a = tokenize(actual),
    b = tokenize(expected);
  const numeric = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i;
  const eps = options.tolerance ?? 1e-6;
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const x = a[i]?.[0],
      y = b[i]?.[0];
    if (x === y) continue;
    if (
      options.mode === "numeric" &&
      x &&
      y &&
      numeric.test(x) &&
      numeric.test(y) &&
      Number.isFinite(eps) &&
      eps >= 0 &&
      Math.abs(Number(x)) <= Number.MAX_SAFE_INTEGER &&
      Math.abs(Number(y)) <= Number.MAX_SAFE_INTEGER &&
      Math.abs(Number(x) - Number(y)) <= eps
    )
      continue;
    const line = a[i]
      ? actual.replace(/\r\n?/g, "\n").slice(0, a[i].index).split("\n").length
      : undefined;
    return {
      status: "WA",
      actual,
      mismatchLine: line,
      missing: !x,
      detail:
        i + 1 + " 番目　期待 " + (y ?? "なし") + " ／ 実際 " + (x ?? "なし"),
    };
  }
  return { status: "AC", actual };
}
export function outputStep(events: Event[], line: number) {
  let last;
  for (const e of events)
    if (e.kind === "Output") {
      last = e.step;
      line -=
        e.text.replace(/\r\n?/g, "\n").split("\n").length -
        Number(e.layout === "inline");
      if (line <= 0) return e.step;
    }
  if (
    line === 1 &&
    events.findLast((e) => e.kind === "Output")?.layout === "inline"
  )
    return last;
}

export function compareOutput(
  actual: string,
  item: TestCase,
  options: CompareOptions = {},
): Result {
  if (!item.judge) return { status: "未判定", actual };
  if (options.mode === "words" || options.mode === "numeric")
    return words(actual, item.expected, options);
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
          mismatchLine: i + 1,
          missing: got[i] === undefined,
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
        mismatchLine: i + 1,
        actual,
        detail: `${i + 1} 行 ${j + 1} 列　期待 ${repr(b[j])} ／ 実際 ${repr(a[j])}`,
      };
    }
  }
  return { status: "AC", actual };
}
export function stdout(events: Event[]) {
  return events
    .map((e) =>
      e.kind === "Output" ? e.text + (e.layout === "inline" ? "" : "\n") : "",
    )
    .join("");
}
export async function runCases(
  source: string,
  items: TestCase[],
  alive: () => boolean,
  report: (i: number, r: Result) => void,
  run = execute,
  options: CompareOptions = {},
) {
  for (const [i, item] of items.entries()) {
    if (!alive()) break;
    let result: Result;
    try {
      const evaluate = async (code: string) =>
        options.fast
          ? { output: (await profile(code, item.stdin)).output }
          : run(code, item.stdin);
      const trace = await evaluate(source);
      if (!alive()) break;
      if ("Err" in trace) {
        result = {
          status: "RE",
          actual: stdout(trace.Err.history ?? []),
          detail: trace.Err.line + " 行　" + trace.Err.message,
        };
      } else {
        const actual = "output" in trace ? trace.output : stdout(trace.Ok);
        const ref =
          options.reference !== undefined
            ? await evaluate(options.reference)
            : undefined;
        if (ref && "Err" in ref) {
          result = {
            status: "RE",
            actual,
            detail:
              "参照解のエラー　" + ref.Err.line + " 行　" + ref.Err.message,
          };
        } else {
          const expected = ref
            ? "output" in ref
              ? ref.output
              : stdout(ref.Ok)
            : undefined;
          result = compareOutput(
            actual,
            expected === undefined ? item : { ...item, expected, judge: true },
            options,
          );
          if (expected !== undefined) result.reference = expected;
          if (result.status === "WA" && "Ok" in trace) {
            if (ref && "Ok" in ref)
              result.difference = divergence(trace.Ok, ref.Ok);
            result.step = result.mismatchLine
              ? outputStep(trace.Ok, result.mismatchLine)
              : undefined;
            if (result.step === undefined) {
              result.missing = true;
              result.step = trace.Ok.length;
            }
            result.causes = causes(
              trace.Ok,
              result.step,
              source,
              result.missing,
            );
          }
        }
      }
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
