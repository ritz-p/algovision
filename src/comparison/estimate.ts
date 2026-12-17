// Least squares with an intercept accounts for constant setup costs.
const models: [string, (n: number) => number][] = [
  ["log n", Math.log2],
  ["n", (n) => n],
  ["n log n", (n) => n * Math.log2(n)],
  ["n²", (n) => n * n],
  ["n³", (n) => n ** 3],
  ["2ⁿ", (n) => 2 ** n],
];
export function fitsFor(ns: number[], values: number[]) {
  const mean = (a: number[]) => a.reduce((x, y) => x + y, 0) / a.length;
  if (
    ns.length !== values.length ||
    new Set(ns).size < 5 ||
    Math.max(...ns) < 6
  )
    return [];
  if (values.every((v) => v === values[0])) return [];
  const y = values.map((v) => v - mean(values)),
    variance = y.reduce((sum, v) => sum + v * v, 0);
  const fits = models
    .map(([label, fn]) => {
      const xs = ns.map(fn),
        x = xs.map((v) => v - mean(xs));
      const slope =
        x.reduce((s, v, i) => s + v * y[i], 0) /
        x.reduce((s, v) => s + v * v, 0);
      const residual = y.reduce((s, v, i) => s + (v - x[i] * slope) ** 2, 0);
      return { label, score: slope > 0 ? 1 - residual / variance : 0 };
    })
    .sort((a, b) => b.score - a.score);
  return fits;
}
export function estimate(ns: number[], values: number[]) {
  const fits = fitsFor(ns, values);
  if (!fits.length) {
    if (
      ns.length !== values.length ||
      new Set(ns).size < 5 ||
      Math.max(...ns) < 6
    )
      return "測定点不足";
    return values[0] ? "一定 O(1)" : "操作なし";
  }
  const best = fits[0];
  if (best.score < 0.96) return "ばらつき大・判定保留";
  return (
    "O(" +
    best.label +
    ") に近い　R² " +
    best.score.toFixed(3) +
    (best.score - fits[1].score < 0.003 && best.score < 0.99999
      ? "（候補僅差）"
      : "")
  );
}
