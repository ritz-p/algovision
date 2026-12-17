import { useEffect, useRef, useState, useMemo } from "react";
import {
  neighborhood,
  type InputGraph,
  inputGraph,
} from "../editor/inputGraph";
import { useSession } from "../store";
import { graphSteps, latest } from "../editor/traceMaps";
import { TraceControls } from "./TraceMaps";
import { searchPath } from "../editor/searchPath";
import "./debugLab.css";

export function GraphPreview({
  graph: initial,
  close,
  line,
}: {
  graph: InputGraph;
  close: () => void;
  line?: number;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    d.showModal();
    return () => d.close();
  }, []);
  const { history, step, inputs, sample, source, seek } = useSession();
  const [directed, direction] = useState(false),
    [base, first] = useState<0 | 1>(),
    [offset, numbering] = useState<number>();
  const stdin = inputs[sample];
  const g = useMemo(
    () => inputGraph(stdin, base) ?? initial,
    [stdin, initial, base],
  );
  const origin = offset ?? (source.includes("Usize1") ? 0 : g.base);
  const pointsInTime = useMemo(
    () => graphSteps(history.events, g, directed, origin),
    [history, g, directed, origin],
  );
  const current = latest(pointsInTime, step);
  const [manual, choose] = useState<{ step: number; line: number }>();
  const selected =
    manual?.step === step ? manual.line : current ? current.line : line;
  function pick(l: number) {
    const hits = pointsInTime.filter((p) => p.line === l);
    const hit = hits.find((p) => p.step > step) ?? hits[0];
    if (hit) {
      choose(undefined);
      seek(hit.step);
    } else choose({ step, line: l });
  }
  const [zoom, scale] = useState(100),
    [query, type] = useState(""),
    [vertex, focus] = useState<number>();
  const valid =
    query.trim() !== "" &&
    Number.isInteger(+query) &&
    +query >= g.base &&
    +query < g.base + g.n;
  const center =
    vertex ??
    g.edges.find((e) => e.line === selected)?.from ??
    current?.from ??
    0;
  const { width, height, points, edges, ids } = useMemo(
    () => neighborhood(g, center, selected),
    [g, center, selected],
  );
  const pathTo = vertex ?? current?.to ?? center;
  const trace = useMemo(
    () => searchPath(history.events, g, step, origin, directed, pathTo),
    [history, g, step, origin, directed, pathTo],
  );
  const labels = (a: number[]) => a.map((v) => v + g.base).join(" → ");
  const viewport = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const box = viewport.current,
      p = points[ids.indexOf(center)];
    if (box && p) {
      box.scrollLeft = (p.x * zoom) / 100 - box.clientWidth / 2;
      box.scrollTop = (p.y * zoom) / 100 - box.clientHeight / 2;
    }
  }, [center, zoom, points, ids]);
  return (
    <dialog
      className="stdin-graph"
      ref={ref}
      aria-label="入力のグラフ"
      onCancel={close}
    >
      <div className="case-top">
        <strong>{g.tree ? "木" : "グラフ"}を検出</strong>
        <span>
          {g.n} 頂点 ・ {g.edges.length} 辺 ・ {g.base} 始まり ・{" "}
          {directed ? "有向" : "無向"}として表示
        </span>
        <button onClick={close}>閉じる ×</button>
      </div>
      <div className="graph-config">
        <button aria-pressed={!directed} onClick={() => direction(false)}>
          無向
        </button>
        <button aria-pressed={directed} onClick={() => direction(true)}>
          有向
        </button>
        <label>
          入力
          <select
            value={base ?? "auto"}
            onChange={(e) =>
              first(
                e.target.value === "auto"
                  ? undefined
                  : (+e.target.value as 0 | 1),
              )
            }
          >
            <option value="auto">自動</option>
            {[0, 1].map((v) => (
              <option
                key={v}
                value={v}
                disabled={!inputGraph(stdin, v as 0 | 1)}
              >
                {v} 始まり
              </option>
            ))}
          </select>
        </label>
        <label>
          コード内
          <select
            value={offset ?? "auto"}
            onChange={(e) =>
              numbering(e.target.value === "auto" ? undefined : +e.target.value)
            }
          >
            <option value="auto">自動（{origin}）</option>
            <option value="0">0 始まり</option>
            <option value="1">1 始まり</option>
          </select>
        </label>
        {current && (
          <b>
            現在 {current.from + g.base}
            {current.to !== undefined ? " → " + (current.to + g.base) : ""}
          </b>
        )}
      </div>
      <TraceControls points={pointsInTime} />
      <form
        className="graph-search"
        onSubmit={(e) => {
          e.preventDefault();
          if (valid) focus(+query - g.base);
        }}
      >
        <input
          type="number"
          aria-label="頂点番号"
          placeholder={g.base + "〜" + (g.base + g.n - 1)}
          min={g.base}
          max={g.base + g.n - 1}
          value={query}
          onChange={(e) => type(e.target.value)}
        />
        <button disabled={!valid}>頂点検索</button>
        <button
          type="button"
          onClick={() => {
            focus(undefined);
            type("");
          }}
        >
          追従
        </button>
        <label>
          ズーム{" "}
          <input
            aria-label="ズーム"
            type="range"
            min={40}
            max={200}
            step={10}
            value={zoom}
            onChange={(e) => scale(+e.target.value)}
          />{" "}
          {zoom}%
        </label>
        <span>
          頂点 {center + g.base} ・ 表示 {ids.length} 頂点 / {edges.length} 辺
        </span>
      </form>
      <div className="graph-run" aria-label="探索の記録">
        <span className="phase">
          未訪問 {Math.max(0, g.n - trace.open.size - trace.closed.size)}
          {"　"}
          <b>探索中 {trace.open.size}</b>　確定（推定） {trace.closed.size}
        </span>
        {trace.priority ? (
          <span>
            <b>最小ヒープ</b>
            {"　"}
            {trace.heap
              .map((p) => "(" + p.cost + ", " + (p.vertex + g.base) + ")")
              .join(" ") || "空"}
            {"　"}
            {trace.picked &&
              "直近の取出し (" +
                trace.picked.cost +
                ", " +
                (trace.picked.vertex + g.base) +
                ")" +
                (trace.picked.cost >
                (trace.distance.get(trace.picked.vertex) ?? Infinity)
                  ? "　古い候補"
                  : "")}
          </span>
        ) : (
          trace.queue.length > 0 && (
            <span>
              <b>待機列</b>　{labels(trace.queue)}
            </span>
          )
        )}
        {trace.relaxation && <span>{trace.relaxation}</span>}
        <span>
          <b>訪問順（推定）</b>　{labels(trace.order) || "未訪問"}
        </span>
        <span>
          <b>頂点 {pathTo + g.base} への経路</b>
          {"　"}
          {trace.path.length > 1 ? labels(trace.path) : "—"}
        </span>
        {trace.distance.has(pathTo) ? (
          <span>距離 {trace.distance.get(pathTo)}</span>
        ) : (
          trace.path.length > 1 && (
            <span>経路の辺数 {trace.path.length - 1}</span>
          )
        )}
      </div>
      <div className="graph-input-body">
        <div ref={viewport}>
          <svg
            width={(width * zoom) / 100}
            height={(height * zoom) / 100}
            viewBox={"0 0 " + width + " " + height}
            role="img"
            aria-label={g.tree ? "木" : "グラフ"}
          >
            {edges.map(({ from, to, weight, line: l }, i) => {
              const a = points[ids.indexOf(from)],
                b = points[ids.indexOf(to)],
                active = l === selected;
              const onPath =
                trace.route.has(from * g.n + to) ||
                (!directed && trace.route.has(to * g.n + from));
              const color = onPath
                ? "#d3a4ff"
                : active
                  ? "var(--yellow)"
                  : "#728aad";
              const rank = edges
                .slice(0, i)
                .filter(
                  (e) =>
                    (e.from === from && e.to === to) ||
                    (e.from === to && e.to === from),
                ).length;
              const dx = b.x - a.x,
                dy = b.y - a.y,
                len = Math.max(1, Math.hypot(dx, dy));
              const bend = (rank % 2 ? 1 : -1) * Math.ceil(rank / 2) * 54;
              const x = (a.x + b.x) / 2 - (bend * dy) / len,
                y = (a.y + b.y) / 2 + (bend * dx) / len;
              return (
                <g
                  key={i}
                  onClick={() => pick(l)}
                  style={{ cursor: "pointer" }}
                >
                  {from === to ? (
                    <circle
                      cx={a.x + 15}
                      cy={a.y - 16}
                      r={17}
                      fill="none"
                      stroke={color}
                      strokeWidth={active ? 4 : 2}
                    />
                  ) : (
                    <path
                      d={`M${a.x} ${a.y} Q${x} ${y} ${b.x} ${b.y}`}
                      fill="none"
                      stroke={color}
                      strokeWidth={active ? 4 : 2}
                    />
                  )}
                  {directed && (
                    <path
                      d="M0 0 L-11 -5 L-11 5 Z"
                      fill={color}
                      transform={
                        from === to
                          ? "translate(" +
                            (a.x + 30) +
                            " " +
                            (a.y - 9) +
                            ") rotate(115)"
                          : "translate(" +
                            b.x +
                            " " +
                            b.y +
                            ") rotate(" +
                            (Math.atan2(b.y - y, b.x - x) * 180) / Math.PI +
                            ") translate(-17 0)"
                      }
                    />
                  )}
                  {weight !== undefined && (
                    <text
                      x={from === to ? a.x + 26 : (a.x + b.x + 2 * x) / 4}
                      y={from === to ? a.y - 26 : (a.y + b.y + 2 * y) / 4}
                      textAnchor="middle"
                      stroke="var(--bg)"
                      strokeWidth="5"
                      paintOrder="stroke"
                      fill="var(--ink)"
                    >
                      {weight}
                    </text>
                  )}
                </g>
              );
            })}
            {points.map(({ x, y }, pos) => {
              const i = ids[pos];
              return (
                <g
                  key={i}
                  onClick={() => {
                    focus(i);
                    type(String(i + g.base));
                  }}
                  style={{ cursor: "pointer" }}
                >
                  <circle
                    cx={x}
                    cy={y}
                    r="16"
                    stroke={
                      vertex === i || current?.from === i
                        ? "var(--yellow)"
                        : "var(--mint)"
                    }
                    strokeWidth={
                      current?.from === i || current?.to === i ? 4 : 1
                    }
                    fill={
                      vertex === i || current?.from === i
                        ? "#855911"
                        : current?.to === i
                          ? "#187461"
                          : trace.open.has(i)
                            ? "#365a97"
                            : trace.closed.has(i)
                              ? "#126054"
                              : "#17333a"
                    }
                  >
                    <title>
                      {trace.closed.has(i)
                        ? "確定（推定）"
                        : trace.open.has(i)
                          ? "探索中"
                          : "未訪問"}
                    </title>
                  </circle>
                  <text
                    x={x}
                    y={y + 5}
                    fontSize={g.n >= 1000 ? 10 : 13}
                    textAnchor="middle"
                    fill="var(--ink)"
                  >
                    {i + g.base}
                  </text>
                  {(trace.visited.has(i) || trace.distance.has(i)) && (
                    <text
                      x={x}
                      y={y + 30}
                      fontSize="11"
                      textAnchor="middle"
                      fill="var(--ink)"
                      stroke="var(--bg)"
                      strokeWidth="3"
                      paintOrder="stroke"
                    >
                      {trace.visited.has(i) ? "#" + trace.visited.get(i) : ""}{" "}
                      {trace.distance.has(i)
                        ? "d=" + trace.distance.get(i)
                        : ""}
                    </text>
                  )}
                </g>
              );
            })}
          </svg>
        </div>
        <div>
          {edges.map((e) => (
            <button
              key={e.line}
              aria-pressed={selected === e.line}
              onClick={() => pick(e.line)}
            >
              {e.line} 行　{e.from + g.base} {directed ? "→" : "—"}{" "}
              {e.to + g.base}{" "}
              {e.weight !== undefined ? " (" + e.weight + ")" : ""}
            </button>
          ))}
        </div>
      </div>
    </dialog>
  );
}
