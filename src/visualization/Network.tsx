import { editCell } from "../studio/Direct";
import { useId } from "react";
import { arc, drawSegment, useMotion } from "./motion";
import { useSession } from "../store";
import { incidentCells, matrixFrom } from "./adjacency";
import { treeEdge } from "./structures";
import { useState, useRef } from "react";
import {
  edgesFor,
  inPath,
  positions,
  graphLayout,
  blocked,
  type Point,
} from "./graphLayout";
import { knownDistance, highlights, type ViewProps } from "./model";
export function Network({
  v,
  mode,
  event,
  info,
  remaining = false,
  comparison = false,
}: ViewProps & { remaining?: boolean; comparison?: boolean }) {
  const arrow = useId();
  const { animate, speed, playing, focus, inspectHistory, selection } =
    useSession();
  const undo = useSession((s) =>
    s.reverse && s.playing && s.undoStep
      ? s.history.events[s.undoStep - 1]
      : undefined,
  );
  const action = undo ?? event;
  const swap =
    mode === "tree" && action?.kind === "ArraySwap" && action.name === v.name
      ? action
      : undefined;
  const moving =
    !!swap ||
    !!undo ||
    event?.kind === "ArrayWrite" ||
    event?.kind === "VariableDeclared" ||
    event?.kind === "VariableChanged";
  const { from, t } = useMotion(
    { length: info.path.length, costs: info.distance },
    event?.step ?? 0,
    animate && speed && playing && moving
      ? (focus ? 365 : swap || event?.kind === "ArrayWrite" ? 330 : 70) / speed
      : 0,
  );
  const tree = mode === "tree";
  const cols = v.cols ?? Math.sqrt(v.value.length);
  const flow =
    !!info.residual.length &&
    !tree &&
    !!v.cols &&
    v.cols * v.cols === v.value.length &&
    info.residual.length === v.value.length;
  const matrix =
    remaining && flow
      ? info.residual
      : tree
        ? v.value
        : matrixFrom(v.value, cols, info.neighbors);
  const n = tree ? v.value.length : Math.sqrt(matrix?.length ?? 0);
  const [moved, set] = useState<Record<number, Point>>({});
  const [drag, start] = useState<number>();
  const previousTap = useRef({ i: -1, time: 0 });
  const down = useRef<[number, number] | undefined>(undefined);
  const roles = info.fields;
  const vertex = tree
    ? v.name
    : roles.distance ||
      (info.component.some(Boolean) ? roles.component : roles.seen) ||
      roles.degree ||
      roles.level;
  function address(a: number, b: number) {
    if (!info.neighbors) return a * n + b;
    return v.value.findIndex((x, i) => Math.floor(i / cols) === a && x === b);
  }
  function inspectVertex(i: number) {
    const source = useSession
      .getState()
      .history.at(event?.step ?? 0)
      .vars.findLast((x) => x.name === vertex);
    if (vertex && source)
      inspectHistory({
        name: vertex,
        index: i,
        scope: source.scope,
        label: "頂点 " + i,
      });
    else
      inspectHistory({
        name: flow ? roles.residual : v.name,
        indices: incidentCells(v.value, cols, info.neighbors, i),
        scope: v.scope,
        label: "頂点 " + i,
      });
  }
  if (matrix && !n) return <div className="empty">空の配列</div>;
  if (!matrix || !Number.isInteger(n))
    return (
      <div className="empty">グラフには正方形の隣接行列を指定してください</div>
    );
  const levels = Math.floor(Math.log2(n)) + 1;
  const edges = edgesFor(matrix, tree, n);
  // Keep the same positions when the residual network changes.
  const layout = tree
    ? undefined
    : flow
      ? graphLayout(n, edgesFor(v.value, false, n))
      : graphLayout(n, edges);
  const width = layout?.width ?? Math.max(520, 2 ** (levels - 1) * 56);
  const height = layout?.height ?? Math.max(225, levels * 60);
  const points = (layout?.points ?? positions(n, true, width, height)).map(
    (p, i) => moved[i] ?? p,
  );
  const active = highlights(event, flow ? roles.residual : v.name).map((i) =>
    info.neighbors && !tree
      ? v.value[i] < 0
        ? -1
        : Math.floor(i / cols) * n + v.value[i]
      : i,
  );
  const changed =
    action?.kind === "ArrayWrite" && action.name === info.distanceName
      ? action.index
      : undefined;
  const cost = info.distance.length > 0;
  const labels =
    info.component.length > 0 ||
    info.level.length > 0 ||
    cost ||
    info.degree.length > 0;
  const oriented =
    flow ||
    info.algorithm === "scc" ||
    info.reached.length > 0 ||
    info.degree.length > 0;
  const links = oriented
    ? edges.flatMap((e) =>
        e.directed
          ? [e]
          : [
              { ...e, directed: true },
              { ...e, a: e.b, b: e.a, directed: true },
            ],
      )
    : edges;
  return (
    <div className="scene">
      <svg
        viewBox={"0 0 " + width + " " + (height + (labels ? 14 : 0))}
        style={{ minWidth: width * 0.68, minHeight: height * 0.65 }}
        role="img"
        aria-label={v.name + " " + n + " ノード"}
        onDoubleClick={() => set({})}
        onPointerMove={(e) => {
          if (
            drag === undefined ||
            !e.currentTarget.hasPointerCapture(e.pointerId)
          )
            return;
          const matrix = e.currentTarget.getScreenCTM();
          if (!matrix) return;
          const pos = new DOMPoint(e.clientX, e.clientY).matrixTransform(
            matrix.inverse(),
          );
          set((old) => ({
            ...old,
            [drag]: {
              x: Math.max(23, Math.min(width - 23, pos.x)),
              y: Math.max(23, Math.min(height - 23, pos.y)),
            },
          }));
        }}
        onPointerUp={(e) => {
          if (
            !comparison &&
            drag !== undefined &&
            down.current &&
            Math.hypot(
              e.clientX - down.current[0],
              e.clientY - down.current[1],
            ) < 5
          ) {
            const prev = previousTap.current;
            const now = performance.now();
            if (tree && prev.i === drag && now - prev.time < 450) {
              editCell(v.name, v.scope, drag);
              previousTap.current = { i: -1, time: 0 };
            } else {
              previousTap.current = { i: drag, time: now };
              inspectVertex(drag);
            }
          }
          down.current = undefined;
          start(undefined);
        }}
        onLostPointerCapture={() => start(undefined)}
      >
        <defs>
          <marker
            id={arrow}
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="5"
            markerHeight="5"
            orient="auto-start-reverse"
          >
            <path d="M0 0 L10 5 L0 10Z" fill="#9daecb" />
          </marker>
        </defs>
        {links.map(({ a, b, weight, directed }) => {
          const p = points[a],
            q = points[b],
            len = Math.hypot(q.x - p.x, q.y - p.y) || 1;
          const x = (q.x - p.x) / len,
            y = (q.y - p.y) / len;
          const reversed =
            flow &&
            !remaining &&
            !matrix[b * n + a] &&
            info.path.some((id, i) => id === b && info.path[i + 1] === a);
          const path =
            reversed ||
            (directed
              ? info.path.some((id, i) =>
                  flow
                    ? id === a && info.path[i + 1] === b
                    : id === b && info.path[i + 1] === a,
                )
              : inPath(info.path, a, b)) ||
            treeEdge(a, b, info.seen, info.spanning) ||
            info.chosen.includes(a * n + b) ||
            (!directed && info.chosen.includes(b * n + a));
          const current =
            !tree &&
            (active.includes(a * n + b) ||
              (!directed && active.includes(b * n + a)) ||
              (info.current === a && info.other === b));
          const relaxing =
            changed !== undefined &&
            ((info.current === a && changed === b) ||
              (!directed && info.current === b && changed === a));
          const tone = relaxing
            ? "var(--purple)"
            : path
              ? "var(--mint)"
              : current
                ? "var(--yellow)"
                : "#536887";
          const last = info.path.at(-1),
            prior = info.path.at(-2);
          const added =
            path &&
            from !== null &&
            info.path.length > from.length &&
            ((last === b && prior === a) || (last === a && prior === b));
          const offset = directed && matrix[b * n + a] ? (flow ? 9 : 6) : 0;
          const bend =
            !tree && blocked(points, a, b)
              ? 65
              : labels && a !== b && Math.abs(p.x - q.x) < 20
                ? 55
                : 0;
          // On diagonal crossings, label closer to the tail. Centered labels
          // otherwise cover one another on the two crossing edges.
          const fraction =
            flow && !bend && Math.abs(y) > 0.2 && Math.abs(x) > 0.2 && len > 140
              ? 0.33
              : 0.5;
          const labelOffset = bend ? bend * 0.56 : -offset * (flow ? 1.35 : 2);
          const cx = (p.x + q.x) / 2 + y * bend,
            cy = (p.y + q.y) / 2 - x * bend;
          const k1 = 20 / (Math.hypot(cx - p.x, cy - p.y) || 1);
          const k2 = 22 / (Math.hypot(cx - q.x, cy - q.y) || 1);
          const d = bend
            ? "M" +
              (p.x + (cx - p.x) * k1) +
              " " +
              (p.y + (cy - p.y) * k1) +
              " Q" +
              cx +
              " " +
              cy +
              " " +
              (q.x + (cx - q.x) * k2) +
              " " +
              (q.y + (cy - q.y) * k2)
            : a === b
              ? "M" + (p.x - 14) + " " + (p.y - 12) + " c-20 -30 48 -30 28 0"
              : "M" +
                (p.x + x * 20 - y * offset) +
                " " +
                (p.y + y * 20 + x * offset) +
                " L" +
                (q.x - x * 22 - y * offset) +
                " " +
                (q.y - y * 22 + x * offset);
          return (
            <g
              key={a + "-" + b}
              className="track-edge"
              onDoubleClick={() => {
                if (!comparison && !remaining && !info.neighbors)
                  editCell(
                    v.name,
                    v.scope,
                    tree ? b : address(a, b),
                    directed || tree ? undefined : address(b, a),
                  );
              }}
              aria-label={"辺 " + a + " → " + b}
              onClick={() => {
                if (comparison) return;
                inspectHistory({
                  name: flow ? roles.residual : v.name,
                  scope: v.scope,
                  index: tree ? b : directed ? address(a, b) : undefined,
                  indices:
                    directed || tree
                      ? undefined
                      : [address(a, b), address(b, a)],
                  label: "辺 " + a + (directed ? " → " : " ↔ ") + b,
                });
              }}
            >
              {(relaxing || added || current) &&
                animate &&
                playing &&
                speed > 0 && (
                  <circle
                    key={event?.step}
                    r={5}
                    fill="var(--yellow)"
                    pointerEvents="none"
                    opacity={0}
                  >
                    <animateMotion
                      path={d}
                      keyPoints={
                        (
                          added
                            ? last === a
                            : relaxing
                              ? changed === a
                              : info.current === b
                        )
                          ? "1;0"
                          : "0;1"
                      }
                      keyTimes="0;1"
                      calcMode="linear"
                      dur={Math.min(750, 320 / speed) + "ms"}
                    />
                    <animate
                      attributeName="opacity"
                      values="0;1;1;0"
                      dur={Math.min(750, 320 / speed) + "ms"}
                    />
                  </circle>
                )}
              <path stroke="transparent" strokeWidth={13} fill="none" d={d} />
              {(added || relaxing) && t < 1 && (
                <path d={d} fill="none" stroke="#536887" strokeWidth="1.8" />
              )}
              <path
                d={d}
                pathLength={1}
                strokeDasharray={reversed ? "0.05 0.025" : "1 1"}
                strokeDashoffset={
                  added || relaxing
                    ? drawSegment(0, 1, t, added ? last === a : changed === a)
                    : 0
                }
                stroke={tone}
                fill="none"
                strokeWidth={relaxing || path || current ? 3 : 1.8}
                markerStart={reversed ? "url(#" + arrow + ")" : undefined}
                markerEnd={
                  directed && !reversed ? "url(#" + arrow + ")" : undefined
                }
              />
              {(flow || weight !== 1 || cost || info.spanning.length > 0) && (
                <text
                  className="weight"
                  x={p.x + (q.x - p.x) * fraction + y * labelOffset}
                  y={p.y + (q.y - p.y) * fraction - x * labelOffset}
                >
                  {flow && !remaining
                    ? Math.max(0, weight - info.residual[a * n + b]) +
                      "/" +
                      weight
                    : weight}
                </text>
              )}
            </g>
          );
        })}
        {points.map((target, i) => {
          const partner =
            swap &&
            (swap.left === i
              ? swap.right
              : swap.right === i
                ? swap.left
                : undefined);
          const { x, y } =
            partner !== undefined && points[partner] && t < 1
              ? arc(points[partner], target, t)
              : target;
          const before =
            changed === i && from !== null ? from.costs[i] : undefined;
          const current =
            (info.current === i && !info.spanning.length) ||
            info.other === i ||
            (tree && active.includes(i)) ||
            (event?.kind === "ArrayWrite" &&
              event.name === info.degreeName &&
              event.index === i);
          const hit =
            info.found === i || info.path.includes(i) || info.order.includes(i);
          const queued = info.frontier.includes(i),
            seen = !!info.seen[i];
          const group = info.component[i];
          const tone = group
            ? ["#61dfbd", "#c1a0ff", "#ffbb73", "#6bafff", "#fb879f"][
                (group - 1) % 5
              ]
            : changed === i
              ? "var(--purple)"
              : current && info.found !== i
                ? "var(--yellow)"
                : hit
                  ? "var(--mint)"
                  : queued
                    ? "var(--purple)"
                    : seen
                      ? "var(--blue)"
                      : "#7087ac";
          const value = tree ? v.value[i] : i;
          return (
            <g
              className="node"
              aria-label={"頂点 " + i}
              key={i}
              transform={"translate(" + x + " " + y + ")"}
              onPointerDown={(e) => {
                down.current = [e.clientX, e.clientY];
                start(i);
                e.currentTarget.ownerSVGElement?.setPointerCapture(e.pointerId);
              }}
            >
              <title>
                {v.name +
                  "[" +
                  i +
                  "]　" +
                  (current
                    ? "現在位置"
                    : hit
                      ? "経路"
                      : queued
                        ? "待機中"
                        : seen
                          ? "訪問済み"
                          : "") +
                  (comparison
                    ? "　ドラッグで移動"
                    : "　選択して履歴を表示・ドラッグで移動")}
              </title>
              {!comparison &&
                selection &&
                "label" in selection &&
                selection.label === "頂点 " + i && (
                  <circle
                    stroke="var(--mint)"
                    fill="none"
                    strokeWidth={1.6}
                    r={25}
                    strokeDasharray="2 3"
                  />
                )}
              {current && t < 1 && (
                <circle
                  r={20 + t * 12}
                  fill="none"
                  stroke={tone}
                  opacity={1 - t}
                  strokeWidth="2"
                />
              )}
              <circle
                r="19"
                fill="#141f31"
                stroke={tone}
                strokeWidth={current || hit ? 3 : 1.7}
              />
              <circle
                r="18"
                fill={tone}
                fillOpacity={current || hit || queued || seen ? 0.28 : 0.04}
              />
              {current && (
                <circle
                  r="23"
                  fill="none"
                  stroke={tone}
                  strokeDasharray="3 3"
                />
              )}
              <text
                fill="#f6f8ff"
                fontSize={String(value).length > 3 ? 10 : 16}
              >
                {value}
              </text>
              {before !== undefined && before !== info.distance[i] && t < 1 && (
                <text
                  y={-26 - 9 * t}
                  className="cost-label"
                  fill="var(--yellow)"
                  opacity={1 - t * t}
                  fontSize="13"
                >
                  {before < 0 ? "∞" : before} → {info.distance[i]}
                </text>
              )}
              {labels && (
                <text className="cost-label" fill={tone} y={33} fontSize="12">
                  {info.component.length
                    ? group
                      ? "C" + group
                      : "未所属"
                    : info.level.length
                      ? info.level[i] < 0
                        ? "—"
                        : "L" + info.level[i]
                      : info.degree.length
                        ? "入 " + info.degree[i]
                        : knownDistance(info, i) ||
                            (changed === i && info.reached.length)
                          ? "g=" + info.distance[i]
                          : "∞"}
                </text>
              )}
              {seen && !current && !hit && !queued && (
                <text x="19" y="-19" fill="var(--mint)" fontSize="12">
                  ✓
                </text>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
}
