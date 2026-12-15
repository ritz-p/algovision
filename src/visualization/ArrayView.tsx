import { useEffect, useRef, useState } from "react";
import { ChartColumn, Grid2X2, ChevronDown, ScanLine } from "lucide-react";
import type { Variable, Event } from "../playback/types";
import { duration } from "../playback/history";
import { detail, labels } from "../playback/describe";
import { useSession } from "../store";

function highlights(e: Event | undefined, name: string) {
  if (e?.kind === "Comparison")
    return [e.left, e.right]
      .filter((a) => a?.name === name)
      .map((a) => a!.index);
  if (e?.kind === "ArraySwap" && e.name === name) return [e.left, e.right];
  if ((e?.kind === "ArrayRead" || e?.kind === "ArrayWrite") && e.name === name)
    return [e.index];
  return [];
}
const colors: Record<string, string> = {
  Comparison: "var(--yellow)",
  ArraySwap: "var(--red)",
  ArrayWrite: "var(--purple)",
  ArrayRead: "var(--mint)",
  ExecutionFinished: "var(--mint)",
};
function Plot({
  v,
  event,
  cells,
}: {
  v: Variable;
  event?: Event;
  cells: boolean;
}) {
  const host = useRef<HTMLDivElement>(null);
  const [size, set] = useState({ w: 480, h: 180 });
  const { speed, animate, playing } = useSession();
  useEffect(() => {
    if (!host.current) return;
    const obs = new ResizeObserver(([entry]) =>
      set({ w: entry.contentRect.width, h: entry.contentRect.height }),
    );
    obs.observe(host.current);
    return () => obs.disconnect();
  }, []);
  const a = v.value as number[];
  const high = highlights(event, v.name);
  const gap = Math.max(
    44,
    Math.min(cells ? 86 : 102, (size.w - 48) / a.length),
  );
  const width = Math.max(size.w, gap * a.length + 40),
    height = Math.max(100, size.h - (width > size.w ? 10 : 0));
  const start = (width - gap * a.length) / 2;
  const max = Math.max(0, ...a),
    min = Math.min(0, ...a);
  const top = 34,
    bottom = height - 34 - (min < 0 ? 20 : 0);
  const scale = (bottom - top) / (max - min || 1);
  const zero = top + (max === 0 && min === 0 ? bottom - top : max * scale);
  const bw = Math.min(gap * (cells ? 0.86 : 0.67), cells ? 70 : 68);
  const time =
    animate && playing && event?.kind === "ArraySwap"
      ? duration(event, speed) * 0.78
      : 0;
  useEffect(() => {
    const el = host.current;
    if (!el || !high.length || !playing) return;
    const pos = start + gap * (high[0] + 0.5);
    if (pos < el.scrollLeft + gap / 2 || pos > el.scrollLeft + size.w - gap / 2)
      el.scrollLeft = pos - size.w / 2;
  }, [event, playing, gap, high, size.w, start]);
  return (
    <div ref={host} className="plot">
      {!a.length ? (
        <div className="empty">空の配列　[ ]</div>
      ) : (
        <svg
          width={width}
          height={height}
          role="img"
          aria-label={v.name + " " + a.join(", ")}
        >
          {!cells &&
            [0, 1, 2, 3, 4].map((n) => (
              <line
                key={n}
                x1="24"
                x2={width - 24}
                y1={top + ((bottom - top) * n) / 4}
                y2={top + ((bottom - top) * n) / 4}
                stroke="var(--grid)"
                strokeDasharray="3 5"
              />
            ))}
          {!cells && (
            <line
              x1="24"
              x2={width - 24}
              y1={zero}
              y2={zero}
              stroke="#46516a"
            />
          )}
          {a.map((value, index) => {
            const active = high.includes(index);
            const fill = active && event ? colors[event.kind] : "var(--blue)";
            const h = cells
              ? Math.min(62, gap * 0.78)
              : Math.max(3, Math.abs(value) * scale);
            const y = cells ? (height - h) / 2 : value >= 0 ? zero - h : zero;
            const x = start + gap * (index + 0.5);
            return (
              <g
                key={v.keys?.[index] ?? index}
                style={{
                  transform: "translateX(" + x + "px)",
                  transition: time
                    ? "transform " + time + "ms cubic-bezier(.22,.72,.25,1)"
                    : "none",
                }}
              >
                <title>
                  {v.name}[{index}] = {value}
                </title>
                <rect
                  x={-bw / 2}
                  y={y}
                  width={bw}
                  height={h}
                  rx={cells ? 7 : 4}
                  fill={fill}
                  fillOpacity={cells ? 0.15 : 1}
                  stroke={active && !cells ? "#ffffff85" : fill}
                  strokeWidth={active ? 2 : 1}
                />
                <text
                  textAnchor="middle"
                  fontSize="16"
                  fontWeight="600"
                  fill={active ? fill : "#dbe5fa"}
                  textLength={
                    String(value).length * 10 > gap - 5 ? gap - 5 : undefined
                  }
                  lengthAdjust="spacingAndGlyphs"
                  y={cells ? height / 2 + 5 : value >= 0 ? y - 10 : y + h + 17}
                >
                  {value}
                </text>
              </g>
            );
          })}
          {a.map((_, i) => (
            <text
              key={i}
              textAnchor="middle"
              fontSize="12"
              x={start + gap * (i + 0.5)}
              y={cells ? height / 2 + 54 : height - 12}
              fill={high.includes(i) && event ? colors[event.kind] : "#8b99b2"}
            >
              {"[" + i + "]"}
            </text>
          ))}
        </svg>
      )}
    </div>
  );
}
export function ArrayView({
  vars,
  event,
}: {
  vars: Variable[];
  event?: Event;
}) {
  const [cells, mode] = useState(false),
    [choice, select] = useState("");
  const arrays = vars.filter(
    (v, i) =>
      Array.isArray(v.value) &&
      vars.findLastIndex((w) => w.name === v.name) === i,
  );
  const target =
    arrays.find((v) => v.name === choice) ??
    arrays.find((v) => highlights(event, v.name).length) ??
    arrays[0];
  const color = event ? (colors[event.kind] ?? "var(--muted)") : "var(--muted)";
  return (
    <section className="visual">
      <div className="panelhead">
        <ChartColumn size={17} />
        可視化
        {target && (
          <label className="choose">
            <span>{target.name}</span>
            <ChevronDown size={14} />
            <select
              aria-label="対象変数"
              value={choice}
              onChange={(e) => select(e.target.value)}
            >
              <option value="">自動選択</option>
              {arrays.map((v) => (
                <option key={v.name} value={v.name}>
                  {v.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <span className="spacer" />
        <div className="switch">
          <button
            className={!cells ? "selected" : ""}
            onClick={() => mode(false)}
            title="棒グラフ"
          >
            <ChartColumn size={14} />
            棒グラフ
          </button>
          <button
            className={cells ? "selected" : ""}
            onClick={() => mode(true)}
            title="セル表示"
          >
            <Grid2X2 size={14} />
            セル
          </button>
        </div>
      </div>
      {target ? (
        <Plot key={target.name} v={target} event={event} cells={cells} />
      ) : (
        <div className="empty">
          <ScanLine size={24} />
          配列が作成されるとここに表示されます
        </div>
      )}
      <div className="legend">
        <div className="instruction" style={{ color }}>
          {event ? (
            <>
              <strong>{labels[event.kind]}</strong>
              <code>{detail(event)}</code>
            </>
          ) : (
            "実行待ち"
          )}
        </div>
        <span className="spacer" />
        <i />
        通常
        <i className="yellow" />
        比較
        <i className="red" />
        交換
        <i className="purple" />
        更新
      </div>
    </section>
  );
}
