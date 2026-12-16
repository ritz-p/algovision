export type Edge = { from: number; to: number; weight?: number; line: number };
export type InputGraph = {
  n: number;
  base: number;
  edges: Edge[];
  tree: boolean;
  levels: number[][];
};

export function inputGraph(
  stdin: string,
  first?: 0 | 1,
): InputGraph | undefined {
  const lines = stdin
    .split(/\r?\n/)
    .map((text, i) => ({ text: text.trim(), line: i + 1 }))
    .filter((l) => l.text);
  if (lines.length < 2 || lines.length > 4097) return;
  const rows = lines.map(({ text }) =>
    text.split(/\s+/).map((n) => (/^-?\d+$/.test(n) ? Number(n) : NaN)),
  );
  if (rows.some((r) => !r.every(Number.isSafeInteger))) return;
  const [head, ...raw] = rows;
  const [n, m = n - 1] = head;
  if (
    n < 1 ||
    n > 2048 ||
    head.length > 2 ||
    m !== raw.length ||
    ![2, 3].includes(raw[0].length) ||
    raw.some((r) => r.length !== raw[0].length)
  )
    return;
  const base = first ?? (raw.some(([a, b]) => a === 0 || b === 0) ? 0 : 1);
  const adj = Array.from({ length: n }, () => [] as number[]);
  const edges: Edge[] = [];
  for (const [i, [a, b, weight]] of raw.entries()) {
    const from = a - base,
      to = b - base;
    if (from < 0 || to < 0 || from >= n || to >= n) return;
    adj[from].push(to);
    adj[to].push(from);
    edges.push({ from, to, weight, line: lines[i + 1].line });
  }
  const levels = [[0]],
    seen = new Set([0]);
  for (const level of levels) {
    const next: number[] = [];
    for (const u of level)
      for (const v of adj[u])
        if (!seen.has(v)) {
          seen.add(v);
          next.push(v);
        }
    if (next.length) levels.push(next);
  }
  const tree = m === n - 1 && seen.size === n;
  if (head.length === 1 && !tree) return;
  return { n, edges, base, tree, levels };
}

export function neighborhood(g: InputGraph, focus: number, selected?: number) {
  if (g.n <= 64 && g.edges.length <= 256)
    return {
      ids: Array.from({ length: g.n }, (_, i) => i),
      edges: g.edges,
      ...graphLayout(g),
    };
  const adj = Array.from({ length: g.n }, () => [] as number[]);
  const chosen = g.edges.find((e) => e.line === selected);
  for (const { from, to } of g.edges) {
    adj[from].push(to);
    adj[to].push(from);
  }
  const ids = [focus],
    seen = new Set(ids);
  const levels = [[0]];
  for (const level of levels) {
    const next: number[] = [];
    for (const pos of level) {
      const u = ids[pos];
      const priority =
        chosen?.from === u
          ? chosen.to
          : chosen?.to === u
            ? chosen.from
            : undefined;
      for (const v of priority === undefined ? adj[u] : [priority, ...adj[u]]) {
        if (seen.has(v) || ids.length >= 40) continue;
        seen.add(v);
        next.push(ids.length);
        ids.push(v);
      }
    }
    if (next.length) levels.push(next);
  }
  const edges = g.edges
    .filter((e) => seen.has(e.from) && seen.has(e.to))
    .sort((a, b) => Number(b === chosen) - Number(a === chosen))
    .slice(0, 160);
  const layout = graphLayout({ ...g, n: ids.length, levels });
  if (!g.tree) layout.points[0] = { x: layout.width / 2, y: layout.height / 2 };
  return { ids, edges, ...layout };
}
export function graphLayout(g: InputGraph) {
  const width = Math.max(
    620,
    g.tree ? Math.max(...g.levels.map((l) => l.length)) * 54 : g.n * 17,
  );
  const height = g.tree
    ? Math.max(320, 80 * g.levels.length)
    : Math.max(370, width * 0.76);
  const points = Array.from({ length: g.n }, (_, i) => {
    const t = (2 * Math.PI * i) / g.n - Math.PI / 2;
    return {
      x: width / 2 + (width / 2 - 50) * Math.cos(t),
      y: height / 2 + (height / 2 - 52) * Math.sin(t),
    };
  });
  if (g.tree)
    g.levels.forEach((l, d) =>
      l.forEach((u, i) => {
        points[u] = {
          x: (width * (i + 0.5)) / l.length,
          y: (height * (d + 0.5)) / g.levels.length,
        };
      }),
    );
  return { width, height, points };
}
