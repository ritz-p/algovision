export type Branch = {
  id: number;
  parent?: number;
  depth: number;
  group: number;
  column: number;
  side?: string;
};

// A partially updated tree may temporarily have dangling or shared links. Never
// follow the same node twice, even when a user-supplied parent list has cycles.
export function layoutLinks(
  values: number[],
  binary?: { root?: number; left: number[]; right: number[] },
) {
  const n = values.length,
    valid = (v: number) => Number.isInteger(v) && v >= 0 && v < n;
  const roots: number[] = [],
    children = Array.from({ length: n }, () => [] as number[]);
  if (binary) {
    if (binary.root !== undefined && valid(binary.root))
      roots.push(binary.root);
  } else
    values.forEach((p, i) => {
      if (p === i) roots.push(i);
      else if (valid(p)) children[p].push(i);
    });
  const nodes = new Map<number, Branch>();
  let columns = 0,
    depth = 0;
  function place(
    id: number,
    d: number,
    group: number,
    parent?: number,
    side?: string,
  ): Branch | undefined {
    if (!valid(id) || nodes.has(id)) return;
    const node: Branch = { id, parent, group, depth: d, column: 0, side };
    nodes.set(id, node);
    depth = Math.max(depth, d);
    if (binary) {
      place(binary.left[id], d + 1, group, id, "L");
      node.column = columns++;
      place(binary.right[id], d + 1, group, id, "R");
    } else {
      const first = columns;
      for (const child of children[id]) place(child, d + 1, group, id);
      if (columns === first) columns++;
      node.column = (first + columns - 1) / 2;
    }
    return node;
  }
  roots.forEach((id, i) => {
    if (i) columns += 0.35;
    place(id, 0, i);
  });
  return { nodes, columns, depth, roots };
}
export function treeEdge(
  a: number,
  b: number,
  seen: number[],
  parent: number[],
) {
  return (
    (b !== 0 && !!seen[b] && parent[b] === a) ||
    (a !== 0 && !!seen[a] && parent[a] === b)
  );
}
export function parentChange(values: number[], previous: unknown, i: number) {
  if (
    !Array.isArray(previous) ||
    i >= previous.length ||
    values[i] === previous[i]
  )
    return "";
  return (
    (previous[i] === i ? "統合" : "経路圧縮") +
    "　" +
    i +
    " の親 " +
    previous[i] +
    " → " +
    values[i]
  );
}
