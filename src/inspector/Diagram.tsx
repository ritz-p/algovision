import { useId, useLayoutEffect, useRef } from "react";
import { useSession } from "../store";
import type { Origin } from "../playback/types";
import { labels } from "../playback/describe";
import { graph, identity } from "./flow";

export function Diagram({
  root,
  compact = false,
  guards = true,
}: {
  root?: Origin;
  compact?: boolean;
  guards?: boolean;
}) {
  const { history, seek } = useSession();
  const ref = useRef<HTMLDivElement>(null);
  const id = useId().replaceAll(":", "");
  const result = root && graph(history, root, guards);
  const nodes = result ? [...result.nodes] : [];
  const cols = 1 + Math.max(0, ...nodes.map(([, n]) => n.depth));
  const levels = Array.from({ length: cols }, (_, i) =>
    nodes.filter(([, n]) => n.depth === i),
  );
  const w = compact ? 118 : 156,
    gap = compact ? 38 : 56,
    row = compact ? 78 : 94;
  const width = cols * (w + gap) - gap + 32,
    height = Math.max(...levels.map((l) => l.length)) * row + 16;
  const points = new Map<string, { x: number; y: number }>();
  levels.forEach((level, i) =>
    level.forEach(([key], j) =>
      points.set(key, {
        x: 16 + (cols - 1 - i) * (w + gap),
        y: height / 2 + (j - (level.length - 1) / 2) * row,
      }),
    ),
  );
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const center = () => {
      el.scrollLeft = el.scrollWidth;
      el.scrollTop = (el.scrollHeight - el.clientHeight) / 2;
    };
    center();
    const observer = new ResizeObserver(center);
    observer.observe(el);
    return () => observer.disconnect();
  }, [root?.step, root?.index, root?.arg, width, height]);
  if (!root || !result)
    return (
      <div className="inspect-empty">この位置では追跡する値がありません</div>
    );
  return (
    <div className="flow-diagram" ref={ref}>
      <div style={{ width, height }} className="flow-canvas">
        <svg width={width} height={height} aria-hidden>
          <defs>
            {["var(--mint)", "var(--purple)"].map((color, i) => (
              <marker
                key={i}
                id={id + i}
                markerWidth="7"
                markerHeight="7"
                refX="6"
                refY="3.5"
                orient="auto"
              >
                <path d="M0,0 L7,3.5 L0,7" fill={color} />
              </marker>
            ))}
          </defs>
          {result.edges.map(({ from, to, control }) => {
            const start = points.get(from)!,
              end = points.get(to)!,
              x = start.x + w,
              mid = (end.x + x) / 2;
            return (
              <path
                key={from + "-" + to}
                d={`M${x} ${start.y} C${mid} ${start.y} ${mid} ${end.y} ${end.x - 2} ${end.y}`}
                stroke={control ? "var(--purple)" : "var(--mint)"}
                strokeWidth={1.6}
                strokeDasharray={control ? "4 4" : undefined}
                fill="none"
                markerEnd={"url(#" + id + Number(control) + ")"}
              />
            );
          })}
        </svg>
        {nodes.map(([key, n]) => {
          const p = points.get(key)!,
            e = history.events[n.o.step - 1];
          const kind =
            e.kind === "ConditionEvaluated"
              ? "guard"
              : key === identity(root)
                ? "result"
                : "";
          return (
            <button
              key={key}
              className={"flow-node " + kind}
              style={{ width: w, left: p.x, top: p.y }}
              title={n.label + "　" + e.line + " 行目へ移動"}
              onClick={() => seek(e.step)}
            >
              <small>
                {labels[e.kind]} · L{e.line}
              </small>
              <code>{n.label}</code>
              {!compact && (
                <span>{e.flow?.expression || "ステップ " + e.step}</span>
              )}
            </button>
          );
        })}
        {result.partial && (
          <small className="flow-more">
            一部省略 · 入力をクリックして続きを追跡
          </small>
        )}
      </div>
    </div>
  );
}
