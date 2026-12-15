import type { Props } from "./Advanced";
import { highlights } from "./model";
import { useSession } from "../store";
import "./lab.css";

const mint = "var(--mint)",
  gold = "var(--yellow)",
  dim = "#526889",
  violet = "var(--purple)";
const range = (n: number) => Array.from({ length: n }, (_, i) => i);
function model(props: Props) {
  const { fields, vars, v, event } = props;
  const item = (role: string) =>
    role === "data" ? v : vars.findLast((a) => a.name === fields[role]);
  const num = (key: string, fallback = -1) => {
    const x = item(key)?.value;
    return typeof x === "number" ? x : fallback;
  };
  const arr = (key: string) => {
    const x = item(key)?.value;
    return Array.isArray(x) ? x : [];
  };
  const open = (key: string, index?: number) => {
    const a = item(key);
    if (a)
      useSession.getState().inspectHistory({
        name: a.name,
        scope: a.scope,
        index,
        showReads: true,
      });
  };
  function badges(pairs: Record<string, string>) {
    return Object.entries(pairs).map(([role, label]) => {
      const x = item(role)?.value;
      return x === undefined ? null : (
        <button key={role} onClick={() => open(role)}>
          {label} <b>{Array.isArray(x) ? x.join(" → ") || "∅" : String(x)}</b>
        </button>
      );
    });
  }
  const hot = (key: string) => highlights(event, item(key)?.name ?? "");
  return { ...props, num, arr, open, badges, hot, kind: fields.algorithm };
}
type Model = ReturnType<typeof model>;
function dot(
  i: number,
  x: number,
  y: number,
  color: string,
  onClick: () => void,
  label = String(i),
) {
  return (
    <g
      key={i}
      transform={"translate(" + x + " " + y + ")"}
      onClick={onClick}
      data-watch={i}
    >
      <circle r={15} fill="#172439" stroke={color} strokeWidth={2} />
      <text fill="#eff6ff" fontSize={13}>
        {label}
      </text>
    </g>
  );
}
function Geometry({
  v,
  kind,
  num,
  arr,
  badges,
  open,
  itemHit,
}: Model & { itemHit?: boolean }) {
  const pts = range(Math.floor(v.value.length / 2)).map((i) => ({
    x: v.value[2 * i],
    y: v.value[2 * i + 1],
  }));
  if (v.cols !== 2 || !pts.length)
    return <div className="empty">2 列の座標を指定してください</div>;
  const xs = pts.map((p) => p.x),
    ys = pts.map((p) => p.y);
  const xmin = Math.min(...xs),
    xmax = Math.max(...xs),
    ymin = Math.min(...ys),
    ymax = Math.max(...ys);
  const scale = Math.min(464 / (xmax - xmin || 1), 188 / (ymax - ymin || 1));
  const points = pts.map((p) => ({
    x: 265 + (p.x - (xmax + xmin) / 2) * scale,
    y: 121 - (p.y - (ymax + ymin) / 2) * scale,
  }));
  const path = (ids: number[]) =>
    ids
      .filter((i) => points[i])
      .map((i) => points[i].x + "," + points[i].y)
      .join(" ");
  const hull = arr("hull"),
    a = num("a"),
    b = num("b"),
    c = num("c"),
    i = num("i"),
    j = num("j");
  const closest = kind === "closest",
    cross = kind === "intersection";
  const done = hull.length > 1 && num("pass") < 0;
  const active = closest ? [i, j] : [a, b, c];
  const [p, q, r, s] = pts;
  let hit;
  if (cross && itemHit && s) {
    const dx = q.x - p.x,
      dy = q.y - p.y,
      ex = s.x - r.x,
      ey = s.y - r.y,
      det = dx * ey - dy * ex;
    if (det) {
      const t = ((r.x - p.x) * ey - (r.y - p.y) * ex) / det;
      hit = {
        x: points[0].x + t * dx * scale,
        y: points[0].y - t * dy * scale,
      };
    }
  }
  return (
    <>
      <div className="algorithm-state">
        {closest
          ? badges({
              squared: "候補 d²",
              best: "最小 d²",
              a: "点 A",
              b: "点 B",
            })
          : cross
            ? badges({ side: "外積", cross: "判定中", hit: "交差" })
            : badges({ hull: "凸包", cross: "外積" })}
        <span>黄は候補</span>
      </div>
      <div className="scene">
        <svg viewBox="0 0 530 245" aria-label="座標平面">
          {range(11).map((k) => (
            <line
              key={k}
              x1={25 + 48 * k}
              x2={25 + 48 * k}
              y1="18"
              y2="227"
              stroke="#1e2b40"
            />
          ))}
          {range(5).map((k) => (
            <line
              key={k}
              y1={25 + 48 * k}
              y2={25 + 48 * k}
              x1="16"
              x2="514"
              stroke="#1e2b40"
            />
          ))}
          {cross ? (
            <>
              <polyline
                points={path([0, 1])}
                fill="none"
                stroke={mint}
                strokeWidth="3"
              />
              <polyline
                points={path([2, 3])}
                fill="none"
                stroke={violet}
                strokeWidth="3"
              />
              {hit && <circle cx={hit.x} cy={hit.y} r="6" fill={gold} />}
            </>
          ) : (
            <>
              <polyline
                points={path(
                  closest ? [a, b] : done ? [...hull, hull[0]] : hull,
                )}
                fill={done ? mint : "none"}
                fillOpacity=".08"
                stroke={mint}
                strokeWidth="3"
              />
              <polyline
                points={path(active)}
                fill="none"
                stroke={gold}
                strokeDasharray="5 4"
                strokeWidth="2"
              />
            </>
          )}
          {points.map(({ x, y }, k) => (
            <g key={k} data-watch={k} onClick={() => open("data", k * 2)}>
              <title>{k + "　(" + pts[k].x + ", " + pts[k].y + ")"}</title>
              <circle
                cx={x}
                cy={y}
                r="6"
                stroke="#0d1723"
                strokeWidth="2"
                fill={
                  active.includes(k)
                    ? gold
                    : hull.includes(k)
                      ? mint
                      : "#99baff"
                }
              />
              <text className="weight" x={x} y={y - 14} fontSize="12">
                {k}
              </text>
            </g>
          ))}
        </svg>
      </div>
      <div className="lab-strip">
        {pts.map(({ x, y }, k) => (
          <button
            key={k}
            className={active.includes(k) ? "now" : ""}
            onClick={() => open("data", k * 2)}
          >
            {k} ({x},{y})
          </button>
        ))}
      </div>
    </>
  );
}
function Matching({ v, arr, num, badges, open }: Model) {
  const m = v.cols ?? 1,
    n = v.value.length / m,
    h = Math.max(220, Math.max(n, m) * 46);
  const y = (i: number, count: number) => (h * (i + 0.5)) / count;
  const route = arr("path"),
    partners = arr("left");
  return (
    <>
      <div className="algorithm-state">
        {badges({ total: "組数" })}
        <span>緑はマッチ済み　黄は増加路</span>
      </div>
      <div className="scene">
        <svg
          viewBox={"0 0 440 " + h}
          style={{ minHeight: h * 0.8 }}
          aria-label="二部グラフ"
        >
          {v.value.map((x, k) => {
            if (!x) return null;
            const a = Math.floor(k / m),
              b = k % m;
            const matched = partners[a] === b;
            const onPath = route.some(
              (id, i) =>
                id === a && (route[i - 1] === n + b || route[i + 1] === n + b),
            );
            return (
              <line
                key={k}
                data-watch={k}
                x1={81}
                x2={359}
                y1={y(a, n)}
                y2={y(b, m)}
                stroke={onPath ? gold : matched ? mint : dim}
                strokeWidth={onPath || matched ? 3 : 1.4}
                strokeDasharray={onPath && !matched ? "7 4" : undefined}
                onClick={() => open("data", k)}
              />
            );
          })}
          {range(n).map((i) =>
            dot(
              i,
              81,
              y(i, n),
              num("current") === i ? gold : partners[i] >= 0 ? mint : dim,
              () => open("left", i),
              "L" + i,
            ),
          )}
          {range(m).map((i) =>
            dot(
              n + i,
              359,
              y(i, m),
              num("other") === i ? gold : arr("right")[i] >= 0 ? mint : dim,
              () => open("right", i),
              "R" + i,
            ),
          )}
        </svg>
      </div>
      <div className="lab-strip">
        増加路　
        {route
          .slice()
          .reverse()
          .map((id) => (id < n ? "L" + id : "R" + (id - n)))
          .join(" → ") || "探索中"}
      </div>
    </>
  );
}
function Ancestors({ v, arr, num, badges, open, hot, event, fields }: Model) {
  const parent = arr("parent"),
    cols = v.cols ?? 1;
  const depth = arr("depth"),
    levels = Math.max(1, ...depth);
  if (
    !parent.length ||
    depth.length !== parent.length ||
    depth.some((d) => !Number.isInteger(d) || d < 0 || d > parent.length)
  )
    return <div className="empty">親と深さの配列を確認してください</div>;
  const layers = range(levels + 1).map((d) =>
    range(parent.length).filter((i) => depth[i] === d),
  );
  const w = Math.max(510, ...layers.map((l) => l.length * 45)),
    height = levels * 42 + 38;
  const points = parent.map((_, i) => ({
    x: (w * (layers[depth[i]].indexOf(i) + 0.5)) / layers[depth[i]].length,
    y: 19 + depth[i] * 42,
  }));
  const input = event?.flow?.inputs
    .map((o) => useSession.getState().history.events[o.step - 1])
    .find((e) => e.kind === "ArrayRead" && e.name === v.name);
  const read =
      hot("data")[0] ?? (input?.kind === "ArrayRead" ? input.index : undefined),
    a = num("a"),
    b = num("b"),
    answer = num("answer");
  const jump =
    event?.kind === "VariableChanged" &&
    [fields.a, fields.b].includes(event.name);
  const moved = jump
    ? useSession
        .getState()
        .history.at(event.step)
        .vars.findLast((x) => x.name === event.name)?.previous
    : undefined;
  const start =
    typeof moved === "number"
      ? points[moved]
      : read === undefined
        ? undefined
        : points[read % cols];
  const end = jump
    ? points[Number(event.value)]
    : read === undefined
      ? undefined
      : points[v.value[read]];
  return (
    <>
      <div className="algorithm-state">
        {badges({ a: "A", b: "B", current: "k", answer: "共通祖先" })}
      </div>
      <div className="scene">
        <svg
          viewBox={"0 0 " + w + " " + height}
          style={{ minWidth: w * 0.76, minHeight: height * 0.49 }}
          aria-label="祖先へのジャンプ"
        >
          {points.map(
            (p, i) =>
              points[parent[i]] && (
                <line
                  key={i}
                  x1={p.x}
                  y1={p.y}
                  x2={points[parent[i]].x}
                  y2={points[parent[i]].y}
                  stroke={dim}
                  strokeWidth="2"
                />
              ),
          )}
          {start && end && (
            <path
              d={[
                "M",
                start.x,
                start.y,
                "Q",
                (start.x + end.x) / 2 + 46,
                (start.y + end.y) / 2,
                end.x,
                end.y,
              ].join(" ")}
              stroke={gold}
              strokeDasharray="5 3"
              strokeWidth="3"
              fill="none"
            />
          )}
          {points.map((p, i) =>
            dot(
              i,
              p.x,
              p.y,
              i === answer ? mint : i === a ? gold : i === b ? violet : dim,
              () => open("parent", i),
            ),
          )}
        </svg>
      </div>
      <div className="lab-table">
        <table>
          <tbody>
            <tr>
              <th>頂点</th>
              {range(cols).map((i) => (
                <th key={i}>{i}</th>
              ))}
            </tr>
            {range(v.value.length / cols).map((k) => (
              <tr key={k}>
                <th>{2 ** k} 上</th>
                {range(cols).map((i) => {
                  const j = k * cols + i;
                  return (
                    <td key={i}>
                      <button
                        className={read === j ? "now" : ""}
                        onClick={() => open("data", j)}
                      >
                        {v.value[j]}
                      </button>
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}
function Subsets({ v, num, arr, badges, open }: Model) {
  const bits = Math.ceil(Math.log2(Math.max(2, v.value.length))),
    mask = num("current"),
    next = num("next"),
    job = num("job"),
    worker = num("worker");
  const binary = (i: number) => i.toString(2).padStart(bits, "0");
  const selected = range(bits).filter((i) => mask >= 0 && mask & (1 << i));
  return (
    <>
      <div className="algorithm-state">
        {badges({ worker: "担当", job: "仕事" })}
        <span>割当済み　{"{" + selected.join(", ") + "}"}</span>
      </div>
      <div className="subset-grid">
        {v.value.map((x, i) => (
          <button
            key={i}
            onClick={() => open("data", i)}
            className={i === mask ? "now" : i === next ? "picked" : ""}
          >
            <small>{binary(i)}</small>
            <b>{x === 99999 ? "∞" : x}</b>
          </button>
        ))}
      </div>
      <div className="lab-strip">
        {next >= 0 && num("candidate") !== -1 ? (
          <>
            {binary(mask)} → {binary(next)}　{v.value[mask]} +{" "}
            {arr("cost")[worker * bits + job]} = {num("candidate")}　遷移先{" "}
            {v.value[next] === 99999 ? "∞" : v.value[next]}
          </>
        ) : (
          "各ビットは仕事の使用状態"
        )}
      </div>
    </>
  );
}
function Words({ kind, v, arr, num, badges, open, hot }: Model) {
  const radius = arr("radius"),
    center = num("current", num("best")),
    length = radius[center] ?? 0;
  const k = num("current"),
    sa = arr("sa");
  if (kind === "manacher")
    return (
      <>
        <div className="algorithm-state">
          {badges({ current: "照合中心", center: "最右の中心", limit: "右端" })}
          <span>
            元の区間 [{Math.floor((center - length) / 2)},{" "}
            {Math.floor((center + length) / 2)})　鏡像{" "}
            {center < num("limit") ? 2 * num("center") - center : "–"}　半径{" "}
            {length}　最長 {radius[num("best")] ?? 0}
          </span>
        </div>
        <div className="word-wrap">
          <div className="radii">
            {v.value.map((c, i) => (
              <button
                key={i}
                className={
                  i === center
                    ? "now"
                    : Math.abs(i - center) <= length
                      ? "picked"
                      : ""
                }
                onClick={() => open("radius", i)}
              >
                <small>{i}</small>
                <b>{c === -1 ? "·" : c}</b>
                <span>{radius[i] ?? "–"}</span>
              </button>
            ))}
          </div>
        </div>
        <div className="lab-strip">上から添字・記号・半径　· は区切り</div>
      </>
    );
  if (kind === "suffix")
    return (
      <>
        <div className="algorithm-state">
          {badges({ a: "開始 A", b: "開始 B", current: "共通長" })}
        </div>
        <div className="word-wrap">
          <div>
            {sa.map((start, r) => (
              <div className="suffix-row" key={r}>
                <button
                  onClick={() => open("sa", r)}
                  className={hot("sa").includes(r) ? "picked" : ""}
                >
                  [{r}] → {start}
                </button>
                {v.value.slice(start).map((x, i) => (
                  <button
                    key={i}
                    onClick={() => open("data", i + start)}
                    className={
                      start === num("a") || start === num("b")
                        ? i === k
                          ? "now"
                          : i < k
                            ? "picked"
                            : ""
                        : ""
                    }
                  >
                    {x}
                  </button>
                ))}
              </div>
            ))}
          </div>
        </div>
      </>
    );
  const cols = v.cols ?? 1,
    states = Math.min(num("size", 1), v.value.length / cols),
    hits = arr("hits"),
    fail = arr("fail"),
    state = num("state");
  const trie = range(states).map(() => ({ depth: 0, parent: 0, char: 0 }));
  v.value.forEach((to, i) => {
    if (to > 0 && trie[to] && trie[Math.floor(i / cols)])
      trie[to] = { parent: Math.floor(i / cols), char: i % cols, depth: 0 };
  });
  trie.forEach((p, i) => {
    if (i) p.depth = trie[p.parent].depth + 1;
  });
  const levels = range(Math.max(0, ...trie.map((t) => t.depth)) + 1).map((d) =>
    range(states).filter((i) => trie[i].depth === d),
  );
  const w = Math.max(450, levels.length * 112),
    h = Math.max(168, ...levels.map((ids) => ids.length * 54));
  const points = trie.map(({ depth: d }, i) => ({
    x: 42 + ((w - 84) * d) / Math.max(1, levels.length - 1),
    y: (h * (levels[d].indexOf(i) + 0.5)) / levels[d].length,
  }));
  return (
    <>
      <div className="algorithm-state">
        {badges({ state: "状態" })}
        <span>
          破線は失敗リンク　緑は出力あり　{hits.length} 件一致　失敗先{" "}
          {fail[state] ?? "–"}　出力パターン{" "}
          {Array.from({ length: 53 }, (_, i) => i)
            .filter(
              (i) => Math.floor((arr("output")[state] ?? 0) / 2 ** i) % 2 === 1,
            )
            .join(", ") || "なし"}
        </span>
      </div>
      <div className="scene">
        <svg
          viewBox={"0 0 " + w + " " + h}
          style={{ minWidth: w * 0.8, minHeight: h * 0.78 }}
          aria-label="パターン照合の状態遷移"
        >
          {trie.map((t, i) => {
            if (!i) return null;
            const p = points[i],
              q = points[t.parent],
              f = points[fail[i]];
            return (
              <g key={i}>
                <line
                  x1={q.x}
                  y1={q.y}
                  x2={p.x}
                  y2={p.y}
                  stroke={dim}
                  strokeWidth={2}
                />
                <text
                  className="weight"
                  fontSize="12"
                  x={(p.x + q.x) / 2}
                  y={(p.y + q.y) / 2 - 6}
                >
                  {t.char}
                </text>
                {f && fail[i] !== 0 && (
                  <path
                    d={[
                      "M",
                      p.x,
                      p.y,
                      "Q",
                      (p.x + f.x) / 2,
                      (p.y + f.y) / 2 + 45,
                      f.x,
                      f.y,
                    ].join(" ")}
                    stroke={violet}
                    fill="none"
                    strokeDasharray="4 5"
                  />
                )}
              </g>
            );
          })}
          {points.map((p, i) =>
            dot(
              i,
              p.x,
              p.y,
              state === i ? gold : arr("output")[i] ? mint : dim,
              () => open("fail", i),
            ),
          )}
        </svg>
      </div>
      <div className="lab-strip">
        照合列{" "}
        {arr("text").map((x, i) => (
          <button
            key={i}
            className={i === k ? "now" : hits.includes(i) ? "picked" : ""}
            onClick={() => open("text", i)}
          >
            {x}
            {hits.includes(i) ? " ✓" : ""}
          </button>
        ))}
        　末尾 {hits.join(", ") || "—"}
      </div>
    </>
  );
}
export function Lab(props: Props) {
  const data = model(props);
  switch (data.kind) {
    case "matching":
      return <Matching {...data} />;
    case "lca":
      return <Ancestors {...data} />;
    case "bitdp":
      return <Subsets {...data} />;
    case "hull":
    case "intersection":
    case "closest":
      return (
        <Geometry
          {...data}
          itemHit={
            props.vars.findLast((x) => x.name === props.fields.hit)?.value ===
            true
          }
        />
      );
    default:
      return <Words {...data} />;
  }
}
