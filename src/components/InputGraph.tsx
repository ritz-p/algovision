import { useEffect, useRef, useState } from "react";
import { graphLayout, type InputGraph } from "../editor/inputGraph";

export function GraphPreview({
  graph: g,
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
  const [selected, pick] = useState(line);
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
          {g.n} 頂点 ・ {g.edges.length} 辺 ・ {g.base} 始まり ・ 無向として表示
        </span>
        <button onClick={close}>閉じる ×</button>
      </div>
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
                  stroke="var(--mint)"
                  fill="#17333a"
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
              {e.line} 行　{e.from + g.base} — {e.to + g.base}{" "}
              {e.weight !== undefined ? " (" + e.weight + ")" : ""}
            </button>
          ))}
        </div>
      </div>
    </dialog>
  );
}
