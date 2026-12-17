import { highlights, type ViewProps } from "./model";
export function RecordView({ v, info, event }: ViewProps) {
  const map = info.kind === "HashMap" || info.kind === "BTreeMap";
  const hot = highlights(event, v.name);
  return (
    <div className="extra-rows">
      <strong>{info.kind || v.name}</strong>
      <div className="fields">
        {!v.value.length && <span className="muted">空です</span>}
        {v.value.map((value, i) =>
          map && i % 2 === 0 ? null : (
            <div
              key={i}
              className={
                hot.includes(i) ||
                (Array.isArray(v.previous) &&
                  v.changed === event?.step &&
                  v.previous[i] !== value)
                  ? "hot"
                  : ""
              }
            >
              <small>
                {map ? "key " + v.value[i - 1] : (info.labels[i] ?? i)}
              </small>
              <b>{value}</b>
            </div>
          ),
        )}
      </div>
    </div>
  );
}
export function chainOrder(
  head: number | undefined,
  links: number[],
  length: number,
) {
  const seen = new Set<number>();
  let i = head ?? -1;
  while (i >= 0 && i < length && !seen.has(i)) {
    seen.add(i);
    i = links[i] ?? -1;
  }
  return {
    nodes: [...seen],
    tail: seen.has(i) ? "循環 → " + i : i === -1 ? "終端" : "範囲外",
  };
}
export function Chain({ v, info, event }: ViewProps) {
  const { nodes, tail } = chainOrder(info.root, info.next, v.value.length);
  const hot = highlights(event, info.nextName);
  return (
    <div className="extra-rows">
      <strong>先頭 → 次の添字</strong>
      <div className="fields">
        {nodes.map((i) => (
          <div
            key={i}
            className={info.current === i || hot.includes(i) ? "hot" : ""}
          >
            <small>[{i}]</small>
            <b>{v.value[i]}</b>
            <small>→ {info.next[i]}</small>
          </div>
        ))}
        <span>{tail}</span>
      </div>
      <div className="muted">
        未接続　
        {v.value
          .flatMap((v, i) => (nodes.includes(i) ? [] : ["[" + i + "] " + v]))
          .join("　") || "なし"}
      </div>
    </div>
  );
}
type Node = {
  id: number;
  x: number;
  depth: number;
  parent?: Node;
  letter?: number;
};
export function trieLayout(data: number[], cols: number) {
  const nodes = new Map<number, Node>();
  let leaves = 0,
    height = 0;
  function visit(id: number, depth: number, parent?: Node, letter?: number) {
    if (id < 0 || id >= data.length / cols || nodes.has(id)) return;
    const node: Node = { id, parent, letter, depth, x: 0 };
    nodes.set(id, node);
    height = Math.max(depth, height);
    const start = leaves;
    for (let k = 0; k < cols; k++)
      visit(data[id * cols + k], depth + 1, node, k);
    if (leaves === start) leaves++;
    node.x = (start + leaves) * 42;
  }
  if (cols > 0) visit(0, 0);
  return {
    nodes: [...nodes.values()],
    width: Math.max(84, leaves * 84),
    height: height * 82 + 58,
  };
}
export function Trie({ v, info, event }: ViewProps) {
  const cols = v.cols ?? 1;
  const { nodes, width, height } = trieLayout(v.value, cols);
  const active = highlights(event, v.name);
  const y = (node: Node) => node.depth * 82 + 29;
  return (
    <>
      <div className="scene">
        <svg
          viewBox={"0 0 " + width + " " + height}
          style={{ minWidth: width * 0.72, minHeight: height * 0.72 }}
          aria-label="Trie"
        >
          {nodes.map(
            (n) =>
              n.parent && (
                <g key={n.id}>
                  <line
                    x1={n.parent.x}
                    y1={y(n.parent)}
                    x2={n.x}
                    y2={y(n)}
                    stroke={
                      active.includes(n.parent.id * cols + n.letter!)
                        ? "var(--yellow)"
                        : "#5979a5"
                    }
                    strokeWidth="2"
                  />
                  <text
                    x={(n.parent.x + n.x) / 2}
                    y={y(n) - 41}
                    className="weight"
                  >
                    {n.letter}
                  </text>
                </g>
              ),
          )}
          {nodes.map((n) => (
            <g key={n.id} transform={"translate(" + n.x + " " + y(n) + ")"}>
              <circle
                r="19"
                strokeWidth="2"
                fill="#192b42"
                stroke={
                  n.id === info.current
                    ? "var(--yellow)"
                    : info.terminal[n.id]
                      ? "var(--mint)"
                      : "var(--blue)"
                }
              />
              {!!info.terminal[n.id] && (
                <circle r="15" stroke="var(--mint)" fill="none" />
              )}
              <text fill="white">{n.id}</text>
            </g>
          ))}
        </svg>
      </div>
      <div className="cost-strip">
        辺の数字は記号　・　二重丸は語末　・　{nodes.length} 頂点
      </div>
    </>
  );
}
