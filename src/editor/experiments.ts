import { execute } from "../engine";
import { newCase } from "./inputLab";
import type { Event } from "../playback/types";
export const formats = {
  array: "ランダム配列",
  boundary: "境界値の配列",
  tree: "木",
  graph: "連結グラフ",
  weighted: "重み付き連結グラフ",
  permutation: "順列",
  unique: "重複なしの配列",
  weightedTree: "重み付きの木",
  cycle: "連結グラフ（閉路1個）",
};
export type Format = keyof typeof formats;
// Shrinking only removes edges, so a simple graph stays simple. Check
// connectivity and edge counts before treating the reduced case as valid.
export function validGenerated(f: Format, input: string, base: number) {
  const [n, ...rest] = input.trim().split(/\s+/).map(Number);
  if (!graphFormat(f)) {
    if (f === "unique" || f === "permutation")
      return (
        n > 0 &&
        rest.length === n &&
        new Set(rest).size === n &&
        (f !== "permutation" || rest.every((x) => x >= base && x < base + n))
      );
    return true;
  }
  const [m, ...values] = rest;
  if (n < 2 || n > 64 || m < n - 1 || (f === "cycle" && m !== n)) return false;
  const stride = f === "weighted" || f === "weightedTree" ? 3 : 2;
  const components = Array.from({ length: n }, (_, i) => i);
  if (values.length !== m * stride) return false;
  for (let i = 0; i < values.length; i += stride) {
    const a = components[values[i] - base],
      b = components[values[i + 1] - base];
    if (a === undefined || b === undefined) return false;
    for (let j = 0; j < n; j++) if (components[j] === a) components[j] = b;
  }
  return new Set(components).size === 1;
}
export function graphFormat(f: Format) {
  return (
    f === "graph" ||
    f === "tree" ||
    f === "weighted" ||
    f === "weightedTree" ||
    f === "cycle"
  );
}
export function makeInput(format: Format, n: number, seed: number, base = 1) {
  if (!Number.isInteger(n) || n < 1 || n > 256 || !Number.isSafeInteger(seed))
    throw Error("サイズまたはシードが不正です");
  let state = seed >>> 0;
  const random = (max: number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 4294967296) * max);
  };
  if (format === "unique" || format === "permutation") {
    const pool = Array.from(
      { length: format === "unique" ? 10000 : n },
      (_, i) => (format === "permutation" ? i + base : i),
    );
    for (let i = 0; i < n; i++) {
      const j = i + random(pool.length - i);
      [pool[i], pool[j]] = [pool[j], pool[i]];
    }
    return n + "\n" + pool.slice(0, n).join(" ") + "\n";
  }
  if (format === "array" || format === "boundary") {
    const a = Array.from({ length: n }, (_, i) =>
      format === "array"
        ? random(100)
        : [0, -1, 1, 2147483647, -2147483648][(i + state) % 5],
    );
    return n + "\n" + a.join(" ") + "\n";
  }
  if (n > 64 || n < 2) throw Error("グラフは 2〜64 頂点です");
  const edges = Array.from({ length: n - 1 }, (_, i) => [random(i + 1), i + 1]);
  if (format === "cycle" && n < 3) throw Error("閉路には3頂点以上が必要です");
  if (format !== "tree" && format !== "weightedTree") {
    const pool: number[][] = [];
    for (let v = 1; v < n; v++)
      for (let u = 0; u < v; u++) if (edges[v - 1][0] !== u) pool.push([u, v]);
    while (pool.length && edges.length < (format === "cycle" ? n : n * 2))
      edges.push(pool.splice(random(pool.length), 1)[0]);
  }
  return (
    [
      n + " " + edges.length,
      ...edges.map(([a, b]) =>
        [
          a + base,
          b + base,
          ...(format === "weighted" || format === "weightedTree"
            ? [1 + random(20)]
            : []),
        ].join(" "),
      ),
    ].join("\n") + "\n"
  );
}
export function generated(
  format: Format,
  n: number,
  seed: number,
  base: number,
  count: number,
) {
  return Array.from({ length: count }, (_, i) => ({
    ...newCase(i + 1, makeInput(format, n, seed + i, base)),
    name: formats[format] + " " + n + " #" + (seed + i),
  }));
}
export type Measurement = {
  size: number;
  operations: number;
  steps: number;
  error?: string;
};
export function measure(events: Event[]) {
  return events.reduce(
    (n, e) =>
      n +
      Number(
        [
          "Comparison",
          "ArrayRead",
          "ArrayWrite",
          "ArrayRemove",
          "ArraySwap",
          "VariableChanged",
          "LoopIteration",
        ].includes(e.kind),
      ),
    0,
  );
}
export async function benchmark(
  source: string,
  format: Format,
  max: number,
  seed: number,
  base: number,
  alive: () => boolean,
  report: (v: Measurement) => void,
  run = execute,
) {
  const min = format === "cycle" ? 3 : graphFormat(format) ? 2 : 1;
  const sizes = new Set([
    min,
    ...[16, 8, 4, 2, 1].map((d) => Math.max(min, Math.floor(max / d))),
  ]);
  for (const size of sizes) {
    if (!alive()) break;
    let v: Measurement = { size, operations: 0, steps: 0 };
    try {
      const trace = await run(source, makeInput(format, size, seed, base));
      if ("Err" in trace) v.error = trace.Err.message;
      else v = { size, operations: measure(trace.Ok), steps: trace.Ok.length };
    } catch (e) {
      v.error = String(e);
    }
    if (alive()) report(v);
  }
}
