import { reason } from "../explore/explain";
import { useState, type ReactNode, type PointerEvent } from "react";
import {
  GripVertical,
  Minus,
  Plus,
  RotateCcw,
  X,
  Pin,
  Network,
  MoveDiagonal2,
} from "lucide-react";
import { useSession } from "../store";
import { labels } from "../playback/describe";
import type { State } from "../playback/types";
import { Diagram } from "./Diagram";
import { Memory } from "./Memory";
import {
  current,
  explain,
  inferOperation,
  keyOf,
  live,
  type Target,
} from "./flow";
import "./inspector.css";

const clamp = (n: number, min: number, max: number) =>
  Math.min(max, Math.max(min, n));
type Box = { x: number; y: number; w: number; h: number };
function Panel({
  name,
  initial,
  children,
  front,
  raise,
  tools,
}: {
  name: string;
  initial: Box;
  children: ReactNode;
  front: boolean;
  raise: () => void;
  tools?: ReactNode;
}) {
  const [box, place] = useState(initial),
    [zoom, scale] = useState(100);
  function drag(e: PointerEvent<HTMLElement>, resize = false) {
    if (
      e.button !== 0 ||
      (e.target as HTMLElement).closest("button,label,input")
    )
      return;
    const el = e.currentTarget,
      board = el.parentElement!.parentElement!;
    const x = e.clientX,
      y = e.clientY;
    el.setPointerCapture(e.pointerId);
    el.onpointermove = (move) => {
      const dx = (100 * (move.clientX - x)) / board.clientWidth,
        dy = (100 * (move.clientY - y)) / board.clientHeight;
      place(
        resize
          ? {
              ...box,
              w: clamp(box.w + dx, 30000 / board.clientWidth, 100 - box.x),
              h: clamp(box.h + dy, 14000 / board.clientHeight, 100 - box.y),
            }
          : {
              ...box,
              x: clamp(box.x + dx, 0, 100 - box.w),
              y: clamp(box.y + dy, 0, 100 - box.h),
            },
      );
    };
    el.onlostpointercapture = () => {
      el.onpointermove = null;
    };
  }
  return (
    <div
      className="inspect-panel"
      style={{
        top: box.y + "%",
        left: box.x + "%",
        width: box.w + "%",
        height: box.h + "%",
        zIndex: front ? 2 : 1,
      }}
      onPointerDown={raise}
    >
      <div
        className="inspect-bar"
        onPointerDown={(e) => drag(e)}
        title="ドラッグして移動"
      >
        <GripVertical size={15} />
        <b>{name}</b>
        {tools}
        <span className="spacer" />
        <button
          title={name + "を縮小"}
          disabled={zoom <= 50}
          onClick={() => scale(zoom - 10)}
        >
          <Minus size={14} />
        </button>
        <button title={name + "を等倍に戻す"} onClick={() => scale(100)}>
          {zoom}%
        </button>
        <button
          title={name + "を拡大"}
          disabled={zoom >= 180}
          onClick={() => scale(zoom + 10)}
        >
          <Plus size={14} />
        </button>
      </div>
      <div className="inspect-body" style={{ zoom: zoom + "%" }}>
        {children}
      </div>
      <div
        className="inspect-size"
        title={name + "のサイズ変更"}
        onPointerDown={(e) => drag(e, true)}
      >
        <MoveDiagonal2 size={13} />
      </div>
    </div>
  );
}

export function Inspector({
  state,
  initial,
  close,
}: {
  state: State;
  initial?: Target;
  close: () => void;
}) {
  const { history, step, source, views, seek } = useSession();
  const [pin, pick] = useState<Target | undefined>(initial);
  const [guards, show] = useState(true),
    [version, reset] = useState(0),
    [active, raise] = useState("flow");
  const list = live(state);
  const select = (v?: Target) =>
    pick(v && { name: v.name, scope: v.scope, index: v.index });
  const selected = pin && list.find((v) => keyOf(v) === keyOf(pin));
  const root = current(history, step, state, pin);
  const event = history.events[step - 1],
    focus = root && history.events[root.step - 1];
  const inference = focus && inferOperation(history, focus);
  const binding =
    focus && "name" in focus ? views.byName.get(focus.name) : undefined;
  const code = event && source.split("\n")[event.line - 1]?.trim();
  return (
    <div className="inspector" aria-label="解析ビュー">
      <div className="inspect-controls">
        <Network size={18} />
        <b>解析ビュー</b>
        <Pin size={14} color={pin ? "var(--mint)" : "var(--muted)"} />
        <select
          aria-label="追跡対象"
          value={pin ? keyOf(pin) : ""}
          onChange={(e) =>
            select(list.find((v) => keyOf(v) === e.target.value))
          }
        >
          <option value="">実行位置に追従</option>
          {pin && !selected && (
            <option value={keyOf(pin)}>{pin.name}（範囲外）</option>
          )}
          {list.map((v) => (
            <option key={keyOf(v)} value={keyOf(v)}>
              {v.name}　S{v.scope}
            </option>
          ))}
        </select>
        {pin && selected && Array.isArray(selected.value) && (
          <label>
            要素{" "}
            <select
              aria-label="追跡要素"
              value={pin.index ?? ""}
              onChange={(e) =>
                select({
                  ...pin,
                  index:
                    e.target.value === "" ? undefined : Number(e.target.value),
                })
              }
            >
              <option value="">全体</option>
              {pin.index !== undefined &&
                pin.index >= selected.value.length && (
                  <option value={pin.index}>範囲外</option>
                )}
              {selected.value.map((n, i) => (
                <option key={i} value={i}>
                  [
                  {selected.cols
                    ? Math.floor(i / selected.cols) + "][" + (i % selected.cols)
                    : i}
                  ] = {n}
                </option>
              ))}
            </select>
          </label>
        )}
        {pin && <button onClick={() => select()}>固定解除</button>}
        <span className="spacer" />
        <button title="配置と倍率をリセット" onClick={() => reset(version + 1)}>
          <RotateCcw size={14} />
          配置を戻す
        </button>
        <button onClick={close}>
          <X size={16} />
          エディタへ
        </button>
      </div>
      <div className="inspect-board" key={version}>
        <Panel
          name="データフロー"
          initial={{ x: 0, y: 0, w: 66, h: 64 }}
          front={active === "flow"}
          raise={() => raise("flow")}
          tools={
            <label className="guard-toggle">
              <input
                type="checkbox"
                checked={guards}
                onChange={(e) => show(e.target.checked)}
              />
              分岐条件
            </label>
          }
        >
          <div className="diagram-wrap">
            <Diagram root={root} guards={guards} />
            <div className="flow-caption">
              <span>実線　入力</span>
              {guards && <span>破線　条件</span>}
              <span>ノードを選ぶとその行へ移動</span>
            </div>
          </div>
        </Panel>
        <Panel
          name="メモリ"
          initial={{ x: 66, y: 0, w: 34, h: 100 }}
          front={active === "memory"}
          raise={() => raise("memory")}
        >
          <Memory state={state} selected={pin} select={select} />
        </Panel>
        <Panel
          name="実行の解説"
          initial={{ x: 0, y: 64, w: 66, h: 36 }}
          front={active === "explain"}
          raise={() => raise("explain")}
        >
          <div className="explain">
            {event ? (
              <>
                <div>
                  <strong>{labels[event.kind]}</strong>
                  <code>
                    L{event.line}　{code}
                  </code>
                </div>
                <p>
                  {reason(history, event, views.primary) ??
                    explain(history, event)}
                </p>
                <div className="inspect-reason">
                  {focus && focus.step !== step && (
                    <button onClick={() => seek(focus.step)}>
                      追跡元 #{focus.step}
                    </button>
                  )}
                  {inference ? (
                    <>
                      <b>推定　{inference[0]}</b>
                      {inference[1]}
                    </>
                  ) : binding?.reason ? (
                    <>
                      <b>表示根拠</b>
                      {binding.reason}
                    </>
                  ) : (
                    "処理の種類を特定できないため、実行記録を表示しています。"
                  )}
                </div>
              </>
            ) : (
              <p>ステップを進めると実行内容を表示します。</p>
            )}
          </div>
        </Panel>
      </div>
    </div>
  );
}
