import { drawSegment, useMotion } from "../visualization/motion";
import type { Editor } from "./useEditor";
import type { PointerEvent } from "react";
function point(e: PointerEvent<SVGSVGElement>) {
  return new DOMPoint(e.clientX, e.clientY).matrixTransform(
    e.currentTarget.getScreenCTM()!.inverse(),
  );
}
import { edgesFor, blocked } from "../visualization/graphLayout";
import type { Frame, Graph } from "./search";

export function Diagram({
  graph,
  binary = false,
  frame,
  ms,
  editor,
  id,
}: {
  graph: Graph;
  binary?: boolean;
  frame: Frame;
  ms: number;
  editor: Editor;
  id: string;
}) {
  const { points, weights, start, goal } = graph,
    n = points.length;
  const { order, frontier, path, parent } = frame,
    current = order.at(-1);
  const { t } = useMotion(null, order.length, ms);
  return (
    <svg
      className={"route-map " + editor.tool}
      onPointerDown={(e) => {
        if (e.button !== 0 || e.target !== e.currentTarget) return;
        if (editor.tool === "add") {
          const pos = point(e);
          if (pos.x >= 0 && pos.y >= 0 && pos.x <= 500 && pos.y <= 270)
            editor.add(pos);
        }
      }}
      onPointerMove={(e) => {
        if (e.currentTarget.hasPointerCapture(e.pointerId))
          editor.move(point(e));
      }}
      onLostPointerCapture={editor.finish}
      viewBox="0 0 500 270"
      aria-label={id + "の探索グラフ"}
    >
      <defs>
        <marker
          id={id}
          viewBox="0 0 10 10"
          refX="9"
          refY="5"
          markerWidth="5"
          markerHeight="5"
          orient="auto"
        >
          <path d="M0 0L10 5L0 10Z" fill="#aab9d2" />
        </marker>
      </defs>
      {edgesFor(weights, false, n).map(({ a, b, directed, weight }) => {
        const p = points[a],
          q = points[b],
          len = Math.hypot(q.x - p.x, q.y - p.y);
        const bend =
          (directed && weights[b * n + a] ? 37 : 0) +
          (blocked(points, a, b) ? 60 : 0);
        const mx = (p.x + q.x) / 2,
          my = (p.y + q.y) / 2,
          cx = mx + ((q.y - p.y) * bend) / len,
          cy = my - ((q.x - p.x) * bend) / len;
        const trim = (t: typeof p, r: number) => {
          const k = r / Math.hypot(cx - t.x, cy - t.y);
          return [t.x + (cx - t.x) * k, t.y + (cy - t.y) * k].join(" ");
        };
        const d = "M" + trim(p, 17) + " Q" + cx + " " + cy + " " + trim(q, 19);
        const segment = path.findIndex(
          (v, i) =>
            (v === a && path[i + 1] === b) ||
            (!directed && v === b && path[i + 1] === a),
        );
        const final = segment !== -1;
        const active =
          (current === b && parent[b] === a) ||
          (!directed && current === a && parent[a] === b);
        const visited =
          (order.includes(b) && parent[b] === a) ||
          (!directed && order.includes(a) && parent[a] === b);
        const tone =
          editor.edge?.a === a && editor.edge?.b === b
            ? "var(--red)"
            : final
              ? "var(--mint)"
              : active
                ? "var(--yellow)"
                : visited
                  ? "var(--blue)"
                  : "#516581";
        return (
          <g
            className="g-edge"
            key={a + "-" + b}
            onPointerDown={(e) => {
              if (e.button === 0) editor.pick({ a, b, weight, directed });
            }}
          >
            <title>
              {a}
              {directed ? " → " : " ↔ "}
              {b}　入力重み {weight}
            </title>
            <path d={d} fill="none" stroke="transparent" strokeWidth="13" />
            {(active || final) && t < 1 && (
              <path d={d} fill="none" stroke="#516581" strokeWidth="1.8" />
            )}
            <path
              d={d}
              fill="none"
              pathLength={1}
              strokeDasharray="1 1"
              strokeDashoffset={
                final
                  ? drawSegment(
                      segment,
                      path.length - 1,
                      t,
                      path[segment] === b,
                    )
                  : active
                    ? drawSegment(0, 1, t, current === a)
                    : 0
              }
              stroke={tone}
              strokeWidth={final || active ? 3 : 1.8}
              markerEnd={directed ? "url(#" + id + ")" : undefined}
            />
            <g
              transform={
                "translate(" + (mx + cx) / 2 + " " + (my + cy) / 2 + ")"
              }
            >
              <rect
                x="-12"
                y="-9"
                width="24"
                height="18"
                rx="6"
                fill="#172131"
                stroke={tone}
              />
              <text fill="#e3e9f5" fontSize="12">
                {binary ? Number(weight > 1) : weight}
              </text>
            </g>
          </g>
        );
      })}
      {points.map(({ x, y }, i) => {
        const tone = path.includes(i)
          ? "var(--mint)"
          : i === current
            ? "var(--yellow)"
            : order.includes(i)
              ? "var(--blue)"
              : frontier.includes(i)
                ? "var(--purple)"
                : "#6781a6";
        return (
          <g
            key={i}
            className="g-vertex"
            onPointerDown={(e) => {
              if (e.button !== 0) return;
              if (editor.tool === "move") {
                editor.begin(i);
                e.currentTarget.ownerSVGElement?.setPointerCapture(e.pointerId);
              } else editor.vertex(i);
            }}
            transform={"translate(" + x + " " + y + ")"}
          >
            {editor.first === i && (
              <circle r="21" stroke="var(--red)" strokeWidth="2" fill="none" />
            )}
            {i === current && t < 1 && (
              <circle
                r={18 + t * 13}
                fill="none"
                stroke={tone}
                opacity={1 - t}
                strokeWidth="3"
              />
            )}
            <circle r="17" fill="#121827" stroke={tone} strokeWidth="2.4" />
            <circle r="16" fill={tone} opacity=".17" />
            <text fill="white" fontSize="16">
              {i}
            </text>
            {(i === start || i === goal) && (
              <text y={y < 34 ? 29 : -28} fill="var(--mint)" fontSize="12">
                {start === goal ? "始・終" : i === start ? "始点" : "終点"}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
