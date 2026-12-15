export function matrixFrom(data: number[], cols: number, neighbors: boolean) {
  if (!neighbors) return cols * cols === data.length ? data : undefined;
  const n = data.length / cols;
  if (!Number.isInteger(n) || n > 64 || n < 1) return;
  const matrix = Array<number>(n * n).fill(0);
  for (const [i, v] of data.entries()) {
    if (!Number.isInteger(v) || v < -1 || v >= n) return;
    if (v >= 0) matrix[Math.floor(i / cols) * n + v] = 1;
  }
  return matrix;
}
