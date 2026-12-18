import { useMotion, arc } from "./motion";
import { useLayoutEffect, useRef, useState } from "react";
import { countAt, type CallNode } from "../playback/calls";
import { detail, labels } from "../playback/describe";
import { format, type State, type TraceValue } from "../playback/types";
import { useSession } from "../store";
import "./calls.css";

function short(value: TraceValue) {
  return Array.isArray(value) ? "[" + value.join(",") + "]" : format(value);
}
function caption(node: CallNode) {
  const e = node.entry;
  const args = e.args.map(([, value]) => short(value)).join(", ");
  return e.args.length === 1 && Array.isArray(e.args[0][1])
    ? args
    : e.function + "(" + args + ")";
}
export function CallTree({ calls }: { calls: State["calls"] }) {
  const { history, step, seek, playing, speed, animate } = useSession();
  const tree = history.tree;
  const count = countAt(tree.nodes, step);
  const last = tree.nodes[count - 1];
  const event = history.events[step - 1];
  const active = calls.at(-1)?.entry;
  const focus = event?.kind === "FunctionReturned" ? event.id : active?.id;
  const moving =
    event?.kind === "FunctionEntered" || event?.kind === "FunctionReturned";
  const { t } = useMotion(
    null,
    step,
    playing && animate && moving && speed ? 560 / speed : 0,
  );
  const host = useRef<HTMLDivElement>(null);
  const [size, resize] = useState({ width: 620, height: 220 });
  const [left, scroll] = useState(0);
  useLayoutEffect(() => {
    const el = host.current!;
    const observer = new ResizeObserver(() =>
      resize({ width: el.clientWidth, height: el.clientHeight }),
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const dx = Math.min(180, Math.max(74, (size.width - 12) / tree.columns));
  const dy = Math.min(84, Math.max(42, (size.height - 8) / tree.maxDepth));
  const compact = dy < 50;
  const width = Math.max(size.width, tree.columns * dx + 12);
  const height = Math.max(size.height, dy * tree.maxDepth + 8);
  const x = (n: CallNode) =>
    width / 2 + (n.column - (tree.columns - 1) / 2) * dx;
  const y = (n: CallNode) => 6 + (n.depth - 1) * dy;
  const current =
    tree.ids.get(focus ?? 0) ?? (count ? tree.nodes[0] : undefined);
  const cx = current ? x(current) : width / 2,
    cy = current ? y(current) : 0;
  useLayoutEffect(() => {
    const el = host.current!;
    if (
      cx - dx / 2 < el.scrollLeft ||
      cx + dx / 2 > el.scrollLeft + el.clientWidth
    )
      el.scrollLeft = cx - el.clientWidth / 2;
    if (cy < el.scrollTop || cy + 45 > el.scrollTop + el.clientHeight)
      el.scrollTop = Math.max(0, cy - el.clientHeight / 2);
    scroll(el.scrollLeft);
  }, [cx, cy, dx]);
  const selected = current;
  const end = selected?.exit;
  const locals = selected
    ? (end && end.step <= step
        ? history.at(end.step - 1).vars
        : history.at(step).vars
      ).filter(
        (v) =>
          !selected.entry.args.some(
            ([k]) => k === v.name && v.scope === selected.entry.id,
          ),
      )
    : [];
  const shown = tree.nodes.slice(0, count);
  const visible = (n: CallNode) =>
    x(n) > left - dx && x(n) < left + size.width + dx;
  const action = event ? detail(event) : "";
  return (
    <>
      <div className="call-metrics">
        <b title={active?.function}>{active?.function ?? "main"}()</b>
        <span>
          呼び出し <strong>{count}</strong> 回
        </span>
        <span>
          深さ <strong>{calls.length}</strong> / 最大 {last?.maxDepth ?? 0}
        </span>
        <span className="spacer" />
        <span className="tree-key">● 実行中</span>
        <span className="tree-key">✓ 復帰</span>
      </div>
      <div
        className={"call-scroll" + (compact ? " compact" : "")}
        ref={host}
        onScroll={(e) => scroll(e.currentTarget.scrollLeft)}
      >
        {!count ? (
          <div className="empty">関数の呼び出しを待っています</div>
        ) : (
          <div style={{ width, height, position: "relative" }}>
            <svg width={width} height={height} aria-hidden="true">
              {shown.map((n) => {
                const p = tree.ids.get(n.entry.parent);
                if (
                  !p ||
                  Math.max(x(n), x(p)) < left - dx ||
                  Math.min(x(n), x(p)) > left + size.width + dx
                )
                  return null;
                const a = y(p) + (compact ? 33 : 40),
                  b = y(n),
                  mid = (a + b) / 2;
                return (
                  <path
                    key={n.entry.id}
                    d={["M", x(p), a, "C", x(p), mid, x(n), mid, x(n), b].join(
                      " ",
                    )}
                    stroke={
                      n.entry.id === focus
                        ? "var(--yellow)"
                        : n.exit && n.exit.step <= step
                          ? "#398575"
                          : "#5478b1"
                    }
                    fill="none"
                    strokeWidth="1.6"
                  />
                );
              })}
              {t < 1 &&
                current &&
                moving &&
                (() => {
                  const parent = tree.ids.get(current.entry.parent);
                  if (!parent) return null;
                  const back = event.kind === "FunctionReturned";
                  const point = arc(
                    { x: x(parent), y: y(parent) + 19 },
                    { x: x(current), y: y(current) + 19 },
                    back ? 1 - t : t,
                  );
                  return (
                    <circle
                      cx={point.x}
                      cy={point.y}
                      r={5}
                      fill={back ? "var(--mint)" : "var(--yellow)"}
                    />
                  );
                })()}
            </svg>
            {shown.filter(visible).map((n) => {
              const e = n.entry;
              const exit = n.exit && n.exit.step <= step ? n.exit : undefined;
              const result = exit
                ? exit.result === null
                  ? "()"
                  : format(exit.result)
                : "";
              const isCurrent = active?.id === e.id;
              const nodeWidth = Math.min(176, dx * n.span - 6);
              return (
                <div
                  key={e.id}
                  className={
                    "call-node " +
                    (exit ? "returned" : isCurrent ? "running" : "waiting") +
                    (focus === e.id ? " selected" : "")
                  }
                  style={{
                    transform:
                      focus === e.id && moving
                        ? "scale(" +
                          (exit
                            ? 1 + 0.12 * Math.sin(Math.PI * t)
                            : 0.7 + 0.3 * t) +
                          ")"
                        : undefined,
                    opacity: e.step === step ? 0.3 + 0.7 * t : 1,
                    left: x(n) - nodeWidth / 2,
                    top: y(n),
                    width: nodeWidth,
                  }}
                >
                  <button
                    onClick={() => seek(e.step)}
                    title={detail(e) + "　" + e.line + " 行目の呼び出しへ"}
                  >
                    {caption(n)}
                  </button>
                  {exit ? (
                    <button
                      title={"戻り値 " + result + "　復帰へ移動"}
                      onClick={() => seek(exit.step)}
                    >
                      ✓ {exit.result === null ? "()" : short(exit.result)}
                    </button>
                  ) : (
                    <span>{isCurrent ? "● 実行中" : "復帰待ち"}</span>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
      {selected && (
        <div className="frame-strip">
          <button onClick={() => seek(selected.entry.step)}>
            #{selected.entry.id} {selected.entry.function}(
            {selected.entry.args.map(([k, v]) => k + "=" + short(v)).join(", ")}
            )
          </button>
          {locals.map((v) => (
            <button
              key={v.scope + ":" + v.name}
              onClick={() => seek(v.changed)}
              title="直近の更新へ"
            >
              {v.name} = {short(v.value)}
            </button>
          ))}
          {end && (
            <button disabled={end.step > step} onClick={() => seek(end.step)}>
              戻り値　
              {end.step > step
                ? "未確定"
                : end.result === null
                  ? "()"
                  : short(end.result)}
            </button>
          )}
        </div>
      )}
      <div className="legend">
        <div className="instruction">
          <strong>{event ? labels[event.kind] : "待機中"}</strong>
          <code title={action}>{action}</code>
        </div>
        <span className="spacer" />
        <span className="tree-help">引数・戻り値をクリックして移動</span>
      </div>
    </>
  );
}
