import { useState } from "react";
export function versions(
  root: number,
  sum: number[],
  left: number[],
  right: number[],
) {
  const leaf = (i: number) =>
    [0, 1].map((b) => sum[(b ? right : left)[i] ?? 0] ?? 0);
  return [...leaf(left[root] ?? 0), ...leaf(right[root] ?? 0)];
}
export function Details({
  id,
  arr,
  num,
}: {
  id: string;
  arr: (k: string) => number[];
  num: (k: string) => number;
}) {
  const [a, pickA] = useState(0),
    [b, pickB] = useState(-1);
  const [node, select] = useState(0);
  const parent = arr("parent");
  const u = Math.min(node, Math.max(0, parent.length - 1));
  const roots = arr("roots");
  if (id === "persistent" && roots.length) {
    const last = roots.length - 1;
    const pick = (k: number, set: (i: number) => void) => (
      <select
        aria-label={set === pickA ? "比較元の版" : "比較先の版"}
        value={k > last ? -1 : k}
        onChange={(e) => set(Number(e.target.value))}
      >
        <option value={-1}>最新</option>
        {roots.map((_, i) => (
          <option key={i} value={i}>
            版 {i}
          </option>
        ))}
      </select>
    );
    const [x, y] = [a, b].map((k) =>
      versions(roots[k] ?? roots[last], arr("sum"), arr("left"), arr("right")),
    );
    return (
      <div className="equation">
        {pick(a, pickA)} → {pick(b, pickB)}　
        {x.map((v, i) => (
          <span
            key={i}
            style={{ color: v === y[i] ? "var(--muted)" : "var(--yellow)" }}
          >
            [{i}] {v}→{y[i]}　
          </span>
        ))}
      </div>
    );
  }
  if (id === "euler") {
    const remain = arr("rest").reduce((n, x) => n + x, 0);
    return (
      <div className="equation">
        未使用の辺 {Math.ceil(remain / 2)}　奇数次数 {num("odd")}　復帰済みの辺{" "}
        {Math.max(0, arr("path").length - 1)}
      </div>
    );
  }
  if (!["hld", "treap", "cuts"].includes(id) || !parent.length) return null;
  const chain: number[] = [],
    seen = new Set<number>();
  let i = u;
  while (i >= 0 && i < parent.length && !seen.has(i)) {
    seen.add(i);
    chain.push(i);
    i = parent[i];
  }
  const p = parent[u];
  const label =
    id === "treap"
      ? "キー / 優先度　" +
        chain.map((i) => arr("key")[i] + "/" + arr("priority")[i]).join(" → ")
      : id === "hld"
        ? "根まで　" +
          chain
            .map(
              (v, j) =>
                (j ? (arr("heavy")[v] === chain[j - 1] ? " ━ " : " ┄ ") : "") +
                v,
            )
            .join("") +
          "　部分木 " +
          (arr("size")[u] ?? "–")
        : "low " +
          (arr("low")[u] ?? "–") +
          "　親の発見順 " +
          (arr("order")[p] ?? "–") +
          "　親への辺が橋となる条件は low > 親の発見順";
  return (
    <div className="equation">
      <select
        aria-label="経路の起点"
        value={u}
        onChange={(e) => select(Number(e.target.value))}
      >
        {parent.map((_, j) => (
          <option key={j} value={j}>
            節点 {j}
          </option>
        ))}
      </select>
      　{label}
    </div>
  );
}
