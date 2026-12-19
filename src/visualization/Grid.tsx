import { useState, useEffect } from "react";
import { gridWindow, useFullPlot } from "./window";
import { editCell } from "../studio/Direct";
import { cellText } from "../playback/types";
import { transition } from "../explore/transition";
import { colors, highlights, recentReads, type ViewProps } from "./model";
import { useSession } from "../store";
export function Grid({ v, info, event, mode }: ViewProps) {
  const maze = mode === "maze",
    cols = v.cols ?? Math.max(1, Math.ceil(Math.sqrt(v.value.length)));
  const rows = Math.ceil(v.value.length / cols);
  const { animate, playing, speed, history, seek } = useSession();
  const reads = recentReads(history.events, event, v.name);
  const active = highlights(event, v.name);
  const [focus, setFocus] = useState(0);
  const full = useFullPlot((s) => s.full);
  const hit = active[0] ?? (maze ? info.current : undefined);
  useEffect(() => {
    setFocus(0);
  }, [v.name, v.scope]);
  useEffect(() => {
    if (hit !== undefined && hit >= 0) setFocus(hit);
  }, [v.name, v.scope, hit, event?.step]);
  const {
    indices,
    top,
    left,
    bottom,
    right,
    height: pageRows,
    width: pageCols,
    paged,
  } = gridWindow(v.value.length, cols, focus, full);
  const visible = new Set(indices);
  const max = Math.max(0, ...v.value),
    min = Math.min(0, ...v.value);
  const path = new Set(info.path),
    queue = new Set(info.frontier);
  const w = maze ? 40 : 55,
    h = maze ? 40 : 34;
  const width = w * (right - left) + 36,
    height = h * (bottom - top) + 30;
  if (!v.value.length) return <div className="empty">空の配列</div>;
  const write =
    mode === "grid" && event?.kind === "ArrayWrite" && event.name === v.name
      ? event
      : undefined;
  const choice = write ? transition(history.events, write, cols) : undefined;
  const evidence = new Map<number, number>();
  if (choice)
    for (const [i, candidate] of choice.pair.entries())
      for (const index of candidate.indices) {
        if (!evidence.has(index) || i === choice.decision)
          evidence.set(index, i);
      }
  const rejected = (i: number) =>
    choice &&
    choice.decision >= 0 &&
    evidence.has(i) &&
    evidence.get(i) !== choice.decision;
  const xy = (i: number) => ({
    x: 28 + w * ((i % cols) - left) + w / 2 - 2,
    y: 22 + h * (Math.floor(i / cols) - top) + h / 2 - 2,
  });
  const cell = (i: number) =>
    "[" + Math.floor(i / cols) + "," + (i % cols) + "]";
  const links =
    mode !== "grid"
      ? []
      : write
        ? [...(choice ? evidence.keys() : reads)]
            .filter((i) => i !== write.index)
            .map((i) => [i, write.index])
        : info.path.slice(1).map((to, i) => [info.path[i], to]);
  function inspect(index: number) {
    useSession
      .getState()
      .inspectHistory({ name: v.name, scope: v.scope, index });
    if (maze || !event) return;
    const e = history.events.findLast(
      (e) =>
        e.step <= event.step &&
        e.kind === "ArrayWrite" &&
        e.name === v.name &&
        e.index === index &&
        history.at(e.step).vars.findLast((item) => item.name === v.name)
          ?.scope === v.scope,
    );
    if (e) seek(e.step);
  }
  return (
    <>
      {paged && (
        <nav className="grid-pager" aria-label="行列の表示範囲">
          <button
            disabled={!top}
            onClick={() => setFocus((top - pageRows) * cols + left)}
            aria-label="前の行へ"
          >
            ↑
          </button>
          <span>
            行 {top}–{bottom - 1} / {rows}
          </span>
          <button
            disabled={bottom === rows}
            onClick={() =>
              setFocus(
                bottom * cols +
                  Math.min(left, v.value.length - 1 - bottom * cols),
              )
            }
            aria-label="次の行へ"
          >
            ↓
          </button>
          <button
            disabled={!left}
            onClick={() => setFocus(top * cols + left - pageCols)}
            aria-label="前の列へ"
          >
            ←
          </button>
          <span>
            列 {left}–{right - 1} / {cols}
          </span>
          <button
            disabled={right === cols || top * cols + right >= v.value.length}
            onClick={() => setFocus(top * cols + right)}
            aria-label="次の列へ"
          >
            →
          </button>
        </nav>
      )}
      <div className="scene">
        <svg
          viewBox={"0 0 " + width + " " + height}
          style={{
            minWidth: (right - left) * 27 + 25,
            minHeight: (bottom - top) * 19 + 17,
          }}
          role="img"
          aria-label={v.name + " " + rows + " 行 " + cols + " 列"}
        >
          {Array.from({ length: right - left }, (_, i) => (
            <text className="coord" key={i} x={28 + w * (i + 0.5)} y={14}>
              {i + left}
            </text>
          ))}
          {Array.from({ length: bottom - top }, (_, r) => (
            <text className="coord" key={r} x={12} y={22 + h * (r + 0.5)}>
              {r + top}
            </text>
          ))}
          {indices.map((i) => {
            const n = v.value[i];
            const r = Math.floor(i / cols),
              c = i % cols;
            const wall = maze && n !== 0;
            const current = maze && i === info.current;
            const d = info.distance[i];
            const referenced =
              !maze && (choice ? evidence.has(i) : reads.has(i));
            const highlight = active.includes(i) && event;
            const updated = highlight && event.kind === "ArrayWrite";
            const tone = maze
              ? wall
                ? "#414d64"
                : current
                  ? "var(--yellow)"
                  : path.has(i)
                    ? "var(--mint)"
                    : queue.has(i)
                      ? "var(--purple)"
                      : d >= 0
                        ? "var(--blue)"
                        : "#607394"
              : path.has(i)
                ? "var(--mint)"
                : highlight
                  ? colors[event.kind]
                  : rejected(i)
                    ? "#f3b462"
                    : referenced
                      ? "var(--mint)"
                      : "var(--blue)";
            const value = maze
              ? wall
                ? ""
                : i === 0
                  ? "S"
                  : info.goal === i
                    ? "G"
                    : d >= 0
                      ? String(d)
                      : ""
              : String(cellText(v.type, n));
            const alpha = maze
              ? wall
                ? 0.9
                : current || path.has(i)
                  ? 0.44
                  : d >= 0
                    ? 0.24
                    : 0.06
              : mode === "heat"
                ? 0.05 + (0.72 * (n - min)) / (max - min || 1)
                : path.has(i)
                  ? 0.36
                  : updated
                    ? 0.38
                    : n !== 0
                      ? 0.23
                      : 0.07;
            return (
              <g
                key={i}
                onClick={() => inspect(i)}
                onDoubleClick={() => editCell(v.name, v.scope, i)}
                style={{ cursor: "pointer" }}
                transform={
                  "translate(" +
                  (28 + w * (c - left)) +
                  " " +
                  (22 + h * (r - top)) +
                  ")"
                }
              >
                <title>
                  {v.name}[{r}][{c}] = {cellText(v.type, n)}
                  {!maze ? "　クリックで直近の更新へ" : ""}
                  {maze && d >= 0 ? "　距離 " + d : ""}
                </title>
                <rect
                  width={w - 4}
                  height={h - 4}
                  rx={maze ? 4 : 5}
                  stroke={tone}
                  strokeOpacity={
                    current || highlight || path.has(i) || referenced ? 1 : 0.4
                  }
                  strokeWidth={current || highlight || referenced ? 2 : 1}
                  strokeDasharray={referenced && !highlight ? "4 2" : undefined}
                  fill={tone}
                  fillOpacity={alpha}
                  style={{
                    transition:
                      animate && playing && speed
                        ? "fill-opacity " + 200 / speed + "ms"
                        : "none",
                  }}
                />
                {wall && (
                  <path
                    d="M 9 24 L 24 9 M 15 27 L 27 15"
                    stroke="#697790"
                    strokeWidth="2"
                  />
                )}
                <text
                  x={(w - 4) / 2}
                  y={(h - 4) / 2}
                  fill={current ? "var(--yellow)" : "#eef3ff"}
                  fontSize={Math.max(
                    7,
                    Math.min(15, ((w - 6) / Math.max(1, value.length)) * 1.5),
                  )}
                >
                  {value}
                </text>
              </g>
            );
          })}
          <defs>
            <marker
              id="dp-tip"
              markerWidth="5"
              markerHeight="5"
              refX="4"
              refY="2.5"
              orient="auto"
            >
              <path d="M0 0L5 2.5L0 5Z" fill="var(--mint)" />
            </marker>
            <marker
              id="dp-reject"
              markerWidth="5"
              markerHeight="5"
              refX="4"
              refY="2.5"
              orient="auto"
            >
              <path d="M0 0L5 2.5L0 5Z" fill="#f3b462" />
            </marker>
          </defs>
          {links.map(([i, j], k) => {
            if (
              !visible.has(i) ||
              !visible.has(j) ||
              i < 0 ||
              j < 0 ||
              i >= v.value.length ||
              j >= v.value.length ||
              i === j
            )
              return null;
            const a = xy(i),
              b = xy(j),
              len = Math.hypot(b.x - a.x, b.y - a.y);
            const dx = (b.x - a.x) / len,
              dy = (b.y - a.y) / len;
            return (
              <line
                pointerEvents="none"
                key={k}
                x1={a.x + dx * 10}
                y1={a.y + dy * 10}
                x2={b.x - dx * 11}
                y2={b.y - dy * 11}
                stroke={rejected(i) ? "#f3b462" : "var(--mint)"}
                opacity={write ? 0.85 : 0.75}
                strokeWidth={2}
                markerEnd={rejected(i) ? "url(#dp-reject)" : "url(#dp-tip)"}
                pathLength={1}
                strokeDasharray="1 1"
              >
                {write && animate && playing && speed > 0 && (
                  <animate
                    key={event?.step}
                    attributeName="stroke-dashoffset"
                    from="1"
                    to="0"
                    dur={Math.min(700, 280 / speed) + "ms"}
                  />
                )}
              </line>
            );
          })}
          {maze &&
            info.path.slice(1).map((to, i) => {
              const from = info.path[i];
              if (
                !visible.has(from) ||
                !visible.has(to) ||
                from < 0 ||
                to < 0 ||
                from >= v.value.length ||
                to >= v.value.length
              )
                return null;
              const dx = (to % cols) - (from % cols),
                dy = Math.floor(to / cols) - Math.floor(from / cols);
              if (Math.abs(dx) + Math.abs(dy) !== 1) return null;
              const x = 28 + w * ((from % cols) - left + 0.5) - 2,
                y = 22 + h * (Math.floor(from / cols) - top + 0.5) - 2;
              return (
                <line
                  key={i}
                  x1={x + dx * 12}
                  x2={x + dx * (w - 12)}
                  y1={y + dy * 12}
                  y2={y + dy * (h - 12)}
                  stroke="var(--mint)"
                  strokeWidth="3"
                  strokeLinecap="round"
                />
              );
            })}
        </svg>
      </div>
      {choice ? (
        <div className="dp-choice">
          <div>
            {choice.pair.map((t, i) => (
              <button
                key={i}
                onClick={() => seek(t.step)}
                className={
                  choice.decision === i
                    ? "chosen"
                    : choice.decision >= 0
                      ? "rejected"
                      : ""
                }
              >
                {choice.decision < 0
                  ? "比較"
                  : choice.decision === i
                    ? "採用"
                    : "不採用"}
                　{t.formula}{" "}
                {choice.decision >= 0 && choice.decision !== i
                  ? "（差 " + Math.abs(t.value - choice.chosen.value) + "）"
                  : ""}
              </button>
            ))}
          </div>
          <span>
            {choice.comparison}　→　{choice.target} に{" "}
            {choice.decision < 0 ? choice.chosen.formula : choice.chosen.value}{" "}
            を記録
          </span>
        </div>
      ) : (
        mode === "grid" &&
        (write || info.path.length > 0) && (
          <div className="dp-step">
            {write ? (
              <>
                <span>
                  参照　
                  {[...reads]
                    .map(
                      (i) =>
                        cell(i) +
                        " = " +
                        (i === write.index && Array.isArray(v.previous)
                          ? v.previous[i]
                          : v.value[i]),
                    )
                    .join("　") || "なし"}
                </span>
                <b>
                  更新　{cell(write.index)}　
                  {Array.isArray(v.previous) ? v.previous[write.index] : "—"} →{" "}
                  {write.value}
                </b>
              </>
            ) : (
              <b>解の復元　{info.path.map(cell).join(" → ")}</b>
            )}
          </div>
        )
      )}
    </>
  );
}
