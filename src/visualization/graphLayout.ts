export type Edge = { a: number; b: number; weight: number; directed: boolean };
export type Point = { x: number; y: number };
export function edgesFor(data: number[], tree: boolean, n: number) {
  const edges: Edge[] = [];
  if (tree) {
    for (let b = 1; b < n; b++)
      edges.push({ a: Math.floor((b - 1) / 2), b, weight: 1, directed: false });
  } else {
    for (let a = 0; a < n; a++)
      for (let b = 0; b < n; b++) {
        const weight = data[a * n + b];
        if (!weight) continue;
        const directed = a === b || weight !== data[b * n + a];
        if (directed || a < b) edges.push({ a, b, weight, directed });
      }
  }
  return edges;
}
export function positions(
  n: number,
  tree: boolean,
  w: number,
  h: number,
): Point[] {
  const depth = Math.floor(Math.log2(n || 1));
  return Array.from({ length: n }, (_, i) => {
    if (tree) {
      const level = Math.floor(Math.log2(i + 1)),
        count = 2 ** level;
      return {
        x: w * ((i + 1 - count + 0.5) / count),
        y: depth ? 32 + (level * (h - 64)) / depth : h / 2,
      };
    }
    const a = (i / n) * Math.PI * 2 - Math.PI / 2;
    return {
      x: w / 2 + Math.cos(a) * (w * 0.42),
      y: h / 2 + Math.sin(a) * (h / 2 - 38),
    };
  });
}
export function inPath(path: number[], a: number, b: number) {
  return path.some(
    (p, i) =>
      i > 0 &&
      ((p === a && path[i - 1] === b) || (p === b && path[i - 1] === a)),
  );
}
// Place adjacent levels left to right. For disconnected or dense networks keep the circular layout.
export function graphLayout(n: number, edges: Edge[]) {
  const depth = Array<number>(n).fill(-1);
  const order = [0];
  depth[0] = 0;
  for (const node of order) {
    for (const { a, b, directed } of edges) {
      const next = a === node ? b : !directed && b === node ? a : -1;
      if (next >= 0 && depth[next] === -1) {
        depth[next] = depth[node] + 1;
        order.push(next);
      }
    }
  }
  const last = Math.max(...depth);
  if (order.length !== n || last < 2 || edges.length > n * 2) {
    const width = Math.max(470, n * 27),
      height = Math.max(250, n * 25);
    return { width, height, points: positions(n, false, width, height) };
  }
  const layers = Array.from({ length: last + 1 }, (_, d) =>
    order.filter((i) => depth[i] === d),
  );
  const width = Math.max(485, 80 + last * 95),
    height = Math.max(245, ...layers.map((layer) => layer.length * 73));
  const points = depth.map((d, i) => {
    const group = layers[d],
      row = group.indexOf(i);
    return {
      x: 44 + (d * (width - 88)) / last,
      y: (height * (row + 0.5)) / group.length,
    };
  });
  return { width, height, points };
}

// Route a link around an intervening node instead of drawing through its label.
export function blocked(points: Point[], a: number, b: number) {
  const p = points[a],
    q = points[b];
  const x = q.x - p.x,
    y = q.y - p.y;
  const length = Math.hypot(x, y);
  if (!length) return false;
  return points.some((r, i) => {
    if (i === a || i === b) return false;
    const dx = r.x - p.x,
      dy = r.y - p.y;
    const along = (dx * x + dy * y) / length;
    return (
      along > 0 && along < length && Math.abs(dx * y - dy * x) / length < 24
    );
  });
}
