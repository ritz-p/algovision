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

// History uses offsets in the original storage, not the matrix used to draw it.
export function incidentCells(
  data: number[],
  cols: number,
  neighbors: boolean,
  vertex: number,
) {
  const indices: number[] = [];
  if (neighbors) {
    for (const [index, to] of data.entries()) {
      if (to >= 0 && (Math.floor(index / cols) === vertex || to === vertex))
        indices.push(index);
    }
  } else {
    for (let j = 0; j < cols; j++) {
      indices.push(vertex * cols + j);
      if (j !== vertex) indices.push(j * cols + vertex);
    }
  }
  return indices;
}
