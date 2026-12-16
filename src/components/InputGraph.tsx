import { useEffect, useRef, useState, useMemo } from "react";
import { graphLayout, type InputGraph, inputGraph } from "../editor/inputGraph";
import { useSession } from "../store";
import { graphSteps, latest } from "../editor/traceMaps";
import { TraceControls } from "./TraceMaps";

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
  const { width, height, points } = graphLayout(g);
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
      <div className="graph-input-body">
        <div>
          <svg
            width={width}
            height={height}
            role="img"
            aria-label={g.tree ? "木" : "グラフ"}
          >
            {g.edges.map(({ from, to, weight, line: l }, i) => {
              const a = points[from],
                b = points[to],
                active = l === selected;
              const color = active ? "var(--yellow)" : "#728aad";
              const rank = g.edges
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
            {points.map(({ x, y }, i) => (
              <g key={i}>
                <circle
                  cx={x}
                  cy={y}
                  r="16"
                  stroke={current?.from === i ? "var(--yellow)" : "var(--mint)"}
                  strokeWidth={current?.from === i || current?.to === i ? 4 : 1}
                  fill={
                    current?.from === i
                      ? "#855911"
                      : current?.to === i
                        ? "#187461"
                        : "#17333a"
                  }
                />
                <text x={x} y={y + 5} textAnchor="middle" fill="var(--ink)">
                  {i + g.base}
                </text>
              </g>
            ))}
          </svg>
        </div>
        <div>
          {g.edges.map((e) => (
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
