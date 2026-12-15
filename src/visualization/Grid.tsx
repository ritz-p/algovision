import { colors, highlights, recentReads, type ViewProps } from "./model";
import { useSession } from "../store";
export function Grid({ v, info, event, mode }: ViewProps) {
  const maze = mode === "maze",
    cols = v.cols ?? Math.max(1, Math.ceil(Math.sqrt(v.value.length)));
  const rows = Math.ceil(v.value.length / cols);
  const { animate, playing, speed, history } = useSession();
  const reads = recentReads(history.events, event, v.name);
  const active = highlights(event, v.name);
  const max = Math.max(0, ...v.value),
    min = Math.min(0, ...v.value);
  const path = new Set(info.path),
    queue = new Set(info.frontier);
  const w = maze ? 40 : 55,
    h = maze ? 40 : 34;
  const width = w * cols + 36,
    height = h * rows + 30;
  if (!v.value.length) return <div className="empty">空の配列</div>;
  return (
    <div className="scene">
      <svg
        viewBox={"0 0 " + width + " " + height}
        style={{ minWidth: cols * 27 + 25, minHeight: rows * 23 + 18 }}
        role="img"
        aria-label={v.name + " " + rows + " 行 " + cols + " 列"}
      >
        {Array.from({ length: cols }, (_, i) => (
          <text className="coord" key={i} x={28 + w * (i + 0.5)} y={14}>
            {i}
          </text>
        ))}
        {Array.from({ length: rows }, (_, r) => (
          <text className="coord" key={r} x={12} y={22 + h * (r + 0.5)}>
            {r}
          </text>
        ))}
        {v.value.map((n, i) => {
          const r = Math.floor(i / cols),
            c = i % cols;
          const wall = maze && n !== 0;
          const current = maze && i === info.current;
          const d = info.distance[i];
          const referenced = !maze && reads.has(i);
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
            : highlight
              ? colors[event.kind]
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
            : String(n);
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
              : updated
                ? 0.38
                : n !== 0
                  ? 0.23
                  : 0.07;
          return (
            <g
              key={i}
              transform={"translate(" + (28 + w * c) + " " + (22 + h * r) + ")"}
            >
              <title>
                {v.name}[{r}][{c}] = {n}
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
        {maze &&
          info.path.slice(1).map((to, i) => {
            const from = info.path[i];
            if (
              from < 0 ||
              to < 0 ||
              from >= v.value.length ||
              to >= v.value.length
            )
              return null;
            const dx = (to % cols) - (from % cols),
              dy = Math.floor(to / cols) - Math.floor(from / cols);
            if (Math.abs(dx) + Math.abs(dy) !== 1) return null;
            const x = 28 + w * ((from % cols) + 0.5) - 2,
              y = 22 + h * (Math.floor(from / cols) + 0.5) - 2;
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
  );
}
