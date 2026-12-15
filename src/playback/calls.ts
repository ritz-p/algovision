import type { Event } from "./types";

export type CallNode = {
  entry: Extract<Event, { kind: "FunctionEntered" }>;
  exit?: Extract<Event, { kind: "FunctionReturned" }>;
  children: CallNode[];
  depth: number;
  column: number;
  span: number;
  maxDepth: number;
};

// Precompute stable node positions once. The viewer reveals only events reached so far.
export function indexCalls(events: Event[]) {
  const nodes: CallNode[] = [];
  const ids = new Map<number, CallNode>();
  const stack: CallNode[] = [];
  const returns: number[] = [];
  let recursive = false,
    maxDepth = 0;
  for (const e of events) {
    if (e.kind === "FunctionEntered") {
      if (stack.some((n) => n.entry.function === e.function)) recursive = true;
      const depth = stack.length + 1;
      maxDepth = Math.max(depth, maxDepth);
      const node: CallNode = {
        entry: e,
        depth,
        maxDepth,
        children: [],
        column: 0,
        span: 1,
      };
      ids.get(e.parent)?.children.push(node);
      nodes.push(node);
      ids.set(e.id, node);
      stack.push(node);
    } else if (e.kind === "FunctionReturned") {
      const node = stack.pop();
      if (node) {
        node.exit = e;
        returns.push(e.step);
      }
    }
  }
  let columns = 0;
  function place(node: CallNode) {
    const kids = node.children;
    if (!kids.length) {
      node.column = columns++;
      return;
    }
    const first = columns;
    kids.forEach(place);
    node.column = (kids[0].column + kids[kids.length - 1].column) / 2;
    node.span =
      2 * Math.min(node.column - first + 0.5, columns - node.column - 0.5);
  }
  nodes.filter((n) => !n.entry.parent).forEach(place);
  const hasArrays = events.some(
    (e) =>
      e.kind === "ArrayCreated" ||
      (e.kind === "FunctionEntered" &&
        e.args.some(([, v]) => Array.isArray(v))),
  );
  return {
    nodes,
    hasArrays,
    automatic: recursive || (!hasArrays && nodes.length > 0),
    ids,
    columns,
    maxDepth,
    recursive,
    preview: returns[Math.floor(returns.length * 0.6)] ?? 0,
  };
}
export function countAt(nodes: CallNode[], step: number) {
  let lo = 0,
    hi = nodes.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (nodes[mid].entry.step <= step) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}
