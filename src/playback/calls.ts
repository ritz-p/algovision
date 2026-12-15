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
  const repeated = nodes.filter((n) =>
    n.children.some((c) => c.entry.function === n.entry.function),
  );
  const binary = repeated.filter((n) => {
    const arg = n.entry.args[0]?.[1];
    if (
      typeof arg !== "number" ||
      n.children.length !== 2 ||
      n.children.some((c) => c.entry.function !== n.entry.function)
    )
      return false;
    const children = n.children.map((c) => c.entry.args[0]?.[1]);
    return (
      children.includes(arg - 1) &&
      children.includes(arg - 2) &&
      n.children.every((c) => typeof c.exit?.result === "number") &&
      n.exit?.result ===
        (n.children[0].exit!.result as number) +
          (n.children[1].exit!.result as number)
    );
  });
  const hits = nodes.filter((n) => {
    const i = n.entry.args[0]?.[1],
      cache = n.entry.args[1]?.[1];
    if (
      !n.exit ||
      n.children.length ||
      typeof i !== "number" ||
      !Array.isArray(cache) ||
      cache[i] !== n.exit?.result
    )
      return false;
    return events
      .slice(n.entry.step, n.exit!.step - 1)
      .some(
        (e) =>
          e.kind === "ArrayRead" &&
          e.name === n.entry.args[1][0] &&
          e.index === i,
      );
  });
  const fib = binary.length >= 1 && binary.length === repeated.length;
  const pattern = fib
    ? hits.length
      ? "メモ化再帰"
      : "フィボナッチ型再帰"
    : recursive
      ? repeated.some((n) => n.children.length > 1)
        ? "分岐再帰"
        : "再帰呼び出し"
      : "関数呼び出し";
  const evidence = fib
    ? "引数を 1 と 2 減らした呼び出しの戻り値を加算" +
      (hits.length
        ? "。保存値を読み取り、そのまま復帰した呼び出しが " +
          hits.length +
          " 件"
        : "")
    : recursive
      ? "呼び出し中の関数に再び入る。最大深さ " + maxDepth
      : "ユーザー定義関数に入った順と戻り先";
  return {
    hits,
    pattern,
    evidence,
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
