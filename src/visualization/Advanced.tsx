import { titles } from "./patterns";
import { Lab } from "./Lab";
import { useState } from "react";
import { useSession } from "../store";
import type { Variable } from "../playback/types";
import { highlights, type ViewProps } from "./model";
import { Network } from "./Network";
import "./advanced.css";

export const algorithms: Record<string, string> = {
  ...titles,
  mincost: "最小費用流",
  matching: "二部マッチング",
  lca: "最近共通祖先",
  bitdp: "ビット DP",
  hull: "凸包",
  intersection: "線分交差",
  closest: "最近点対",
  manacher: "Manacher 法",
  suffix: "接尾辞配列",
  aho: "Aho-Corasick 法",
  scc: "強連結成分",
  ford: "Ford-Fulkerson",
  dinic: "Dinic",
  fenwick: "Fenwick Tree",
  lazy: "遅延セグメント木",
  z: "Z-algorithm",
  rolling: "ローリングハッシュ",
};
export type Props = ViewProps & {
  fields: Record<string, string>;
  vars: Variable[];
};
function bindings({ vars, fields }: Props) {
  const get = (role: string) => vars.findLast((v) => v.name === fields[role]);
  const array = (role: string) => {
    const value = get(role)?.value;
    return Array.isArray(value) ? value : [];
  };
  function inspect(v?: Variable, index?: number) {
    if (v)
      useSession
        .getState()
        .inspectHistory({ name: v.name, scope: v.scope, index });
  }
  return { array, inspect, get };
}
function IntervalTree(props: Props) {
  const { v, info, event, fields } = props;
  const { array, inspect, get } = bindings(props);
  const bit = fields.algorithm === "fenwick",
    n = v.value.length - 1;
  const lazy = array("lazy"),
    lo = array("lower"),
    hi = array("upper");
  const marks = highlights(event, v.name),
    tags = highlights(event, fields.lazy);
  if (n < 1) return <div className="empty">表示できる区間がありません</div>;
  const levels = Math.floor(Math.log2(Math.max(n, 1)));
  const w = Math.max(506, bit ? n * 74 : Math.ceil(n / 2) * 72),
    h = 74 * (levels + 1);
  const nodes = v.value.map((value, i) => {
    const depth = Math.floor(Math.log2(i || 1)),
      span = 2 ** depth;
    const width = i & -i;
    const x = bit
      ? ((i - 0.5) * w) / Math.max(1, n)
      : ((i - span + 0.5) * w) / span;
    const y = 36 + 74 * (bit ? levels - Math.log2(width || 1) : depth);
    const parent = bit ? i + width : Math.floor(i / 2);
    const label = bit
      ? "[" + (i - width + 1) + "," + i + "]"
      : hi[i]
        ? "[" + lo[i] + "," + hi[i] + ")"
        : "—";
    return { x, y, i, value, parent, label };
  });
  return (
    <div className="scene">
      <svg
        viewBox={"0 0 " + w + " " + h}
        style={{ minWidth: w * 0.78, minHeight: h * 0.73 }}
        aria-label={algorithms[fields.algorithm]}
      >
        {nodes.slice(1).map(({ x, y, parent, i }) => {
          const p = nodes[parent];
          return p && parent ? (
            <line
              key={i}
              x1={p.x}
              y1={p.y + 20}
              x2={x}
              y2={y - 19}
              stroke={
                info.current === i || info.current === parent
                  ? "var(--yellow)"
                  : "#465f80"
              }
              strokeWidth={1.6}
            />
          ) : null;
        })}
        {nodes.slice(1).map(({ x, y, i, label, value }) => {
          const active = marks.includes(i) || tags.includes(i);
          const color = active
            ? "var(--purple)"
            : info.current === i
              ? "var(--yellow)"
              : lazy[i]
                ? "var(--mint)"
                : "#688ac3";
          return (
            <g key={i} transform={"translate(" + x + " " + y + ")"}>
              <g data-watch={i} onClick={() => inspect(v, i)}>
                <title>
                  {v.name + "[" + i + "] = " + value + "　区間 " + label}
                </title>
                <rect
                  x={-32}
                  y={-23}
                  width={64}
                  height={46}
                  rx={7}
                  fill="#152236"
                  stroke={color}
                  strokeWidth={active ? 2.6 : 1.4}
                />
                <text y={-11} fontSize={11} fill="#b6c9e5">
                  {label}
                </text>
                <text y={8} fontSize={16} fill={active ? color : "#edf4ff"}>
                  {value}
                </text>
              </g>
              {!!lazy[i] && (
                <g data-watch={i} onClick={() => inspect(get("lazy"), i)}>
                  <title>保留値 {lazy[i]}</title>
                  <rect
                    x={10}
                    y={-33}
                    width={26}
                    height={17}
                    rx={5}
                    fill="var(--mint)"
                  />
                  <text x={23} y={-25} fontSize={11} fill="#103129">
                    {lazy[i] > 0 ? "+" : ""}
                    {lazy[i]}
                  </text>
                </g>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
}
function MatchRows(props: Props) {
  const { v, event, info, fields } = props;
  const { array, inspect, get } = bindings(props);
  const z = fields.algorithm === "z";
  const hits = array("foundList"),
    offset = info.current;
  const pattern = array("pattern"),
    length = z ? array("z")[offset ?? 0] : pattern.length;

  function strip(variable: Variable | undefined, start = 0) {
    if (!variable || !Array.isArray(variable.value)) return null;
    const main = variable === v;
    return (
      <div className="match-row">
        <strong>{variable.name}</strong>
        <div style={{ width: start * 45 }} />
        {variable.value.map((x, i) => {
          const inside =
            offset !== undefined && i >= offset && i < offset + length;
          const match = main ? inside : z ? i === offset : true;
          const comparing = highlights(event, variable.name).includes(i);
          return (
            <button
              key={i}
              data-watch={i}
              onClick={() => inspect(variable, i)}
              className={
                comparing
                  ? "comparing"
                  : match
                    ? "matching"
                    : z && main && offset !== undefined && i < length
                      ? "prefix"
                      : ""
              }
            >
              {main && <small>{i}</small>}
              {x}
              {main && hits.includes(i) && <i>✓</i>}
            </button>
          );
        })}
      </div>
    );
  }
  return (
    <div className="match-scroll">
      <div>
        {strip(v)}
        {z ? strip(get("z")) : strip(get("pattern"), offset ?? 0)}
      </div>
    </div>
  );
}
export function Advanced(props: Props) {
  const { fields, info, mode } = props;
  const { inspect, get, array } = bindings(props);
  const [remaining, set] = useState(false);
  const graph = mode === "graph",
    scc = fields.algorithm === "scc",
    bit = fields.algorithm === "fenwick";
  if (
    [
      "matching",
      "lca",
      "bitdp",
      "hull",
      "intersection",
      "closest",
      "manacher",
      "suffix",
      "aho",
    ].includes(fields.algorithm)
  )
    return <Lab {...props} />;
  function value(role: string, label: string) {
    const item = get(role);
    if (!item) return null;
    const v = item.value;
    return (
      <button onClick={() => inspect(item)}>
        {label} <b>{Array.isArray(v) ? v.join(" → ") || "∅" : String(v)}</b>
      </button>
    );
  }
  return (
    <>
      <div className="algorithm-state">
        {graph ? (
          scc ? (
            <>
              {value("total", "成分数")}
              {value("frontier", "探索中")}
              {value("order", "帰りがけ順")}
            </>
          ) : (
            <>
              {value("total", "流量")}
              {value("price", "累計費用")}
              {array("dist").length > 0 &&
                typeof get("sink")?.value === "number" && (
                  <span>
                    単価{" "}
                    {array("dist")[Number(get("sink")?.value)] === 99999
                      ? "∞"
                      : array("dist")[Number(get("sink")?.value)]}
                  </span>
                )}
              {value("delta", "増分")}
              {value("path", "経路")}
              {!remaining &&
                info.path.some(
                  (a, i, p) =>
                    i > 0 && !props.v.value[p[i - 1] * (props.v.cols ?? 0) + a],
                ) && <span>破線は逆辺</span>}
              <button
                className="flow-switch"
                onClick={() => set(!remaining)}
                aria-pressed={remaining}
                title="辺の表示を切り替え"
              >
                {remaining ? "残余容量" : "流量 / 容量"} ⇄
              </button>
            </>
          )
        ) : mode === "heap" ? (
          <>
            {value("total", "合計")}
            {value("current", "添字")}
            {bit ? (
              <span>1 始まり・両端を含む区間の和</span>
            ) : (
              <span>
                区間和　<b>緑のタグ</b> は保留中の加算
              </span>
            )}
          </>
        ) : fields.algorithm === "z" ? (
          <>
            {value("current", "開始")}
            {info.lo !== undefined && (
              <span>
                既知の一致範囲 [{info.lo}, {info.hi})
              </span>
            )}
            {info.current !== undefined && (
              <span>一致長 {array("z")[info.current]}</span>
            )}
          </>
        ) : (
          <>
            {value("hash", "窓")}
            {value("targetHash", "照合値")}
            {value("foundList", "一致位置")}
          </>
        )}
      </div>
      {graph ? (
        <Network {...props} remaining={remaining} />
      ) : mode === "heap" ? (
        <IntervalTree {...props} />
      ) : (
        <MatchRows {...props} />
      )}
    </>
  );
}
