import { create } from "zustand";
import { useMemo, useState, useRef } from "react";
import { useSession } from "../store";
import { keyOf } from "../editor/workspace";
import {
  modes,
  type Mode,
  type ArrayVar,
  overlay,
  type ViewProps,
} from "../visualization/model";
import type { Variable, Event } from "../playback/types";
const choices = [
  "bars",
  "cells",
  "grid",
  "heat",
  "tree",
  "heap",
  "graph",
] as const;
type Tile = { name: string; label: string; color: string; mode: Mode };
type Layout = { cols: number; tiles: Tile[] };
const empty: Layout = { cols: 2, tiles: [] };
export function decode(raw: string | null): Layout {
  try {
    const value = JSON.parse(raw ?? "null");
    if (
      [1, 2].includes(value?.cols) &&
      Array.isArray(value.tiles) &&
      value.tiles.length <= 4 &&
      value.tiles.every(
        (t: Tile) =>
          typeof t.name === "string" &&
          typeof t.label === "string" &&
          /^#[a-f0-9]{6}$/i.test(t.color) &&
          choices.some((m) => m === t.mode),
      )
    )
      return value;
  } catch {
    /* ignore old settings */
  }
  return empty;
}
function key(id: number) {
  return "algovision.layout.1." + keyOf(useSession.getState(), id);
}
const useLayout = create<{ settings: Record<number, Layout> }>(() => ({
  settings: {},
}));
function useBoard() {
  const id = useSession((s) => s.sample);
  const saved = useLayout((s) => s.settings[id]);
  const stored = useMemo(() => {
    try {
      return decode(localStorage.getItem(key(id)));
    } catch {
      return empty;
    }
  }, [id]);
  return saved ?? stored;
}
export function BoardSettings({ done }: { done: () => void }) {
  const { sample, history } = useSession();
  const current = useBoard();
  const [layout, change] = useState(current),
    [msg, error] = useState("");
  const arrays = [
    ...new Set(
      history.events.flatMap((e) =>
        e.kind === "ArrayCreated" ? [e.name] : [],
      ),
    ),
  ];
  function tile(i: number, patch: Partial<Tile>) {
    change({
      ...layout,
      tiles: layout.tiles.map((t, j) => (i === j ? { ...t, ...patch } : t)),
    });
  }
  function apply(l: Layout) {
    try {
      if (l.tiles.length) localStorage.setItem(key(sample), JSON.stringify(l));
      else localStorage.removeItem(key(sample));
    } catch {
      error("表示設定を保存できません");
      return;
    }
    useLayout.setState((s) => ({ settings: { ...s.settings, [sample]: l } }));
    done();
  }
  return (
    <>
      <h3>同期パネル ・ 最大 4 枚</h3>
      <p>
        サンプルごとにこの端末に保存します。左上から順に並び、すべて同じステップを表示します。グラフは正方の隣接行列、二分木は配列表現を指定してください。
      </p>
      <select
        aria-label="列数"
        value={layout.cols}
        onChange={(e) => change({ ...layout, cols: Number(e.target.value) })}
      >
        <option value={1}>縦に並べる</option>
        <option value={2}>2 列</option>
      </select>
      {layout.tiles.map((t, i) => (
        <div className="studio-row" key={i}>
          <select
            aria-label={"対象 " + (i + 1)}
            value={t.name}
            onChange={(e) => tile(i, { name: e.target.value })}
          >
            {[...new Set([t.name, ...arrays])].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
          <select
            aria-label={"形式 " + (i + 1)}
            value={t.mode}
            onChange={(e) => tile(i, { mode: e.target.value as Mode })}
          >
            {choices.map((k) => (
              <option key={k} value={k}>
                {modes[k]}
              </option>
            ))}
          </select>
          <input
            type="color"
            aria-label={"色 " + (i + 1)}
            value={t.color}
            onChange={(e) => tile(i, { color: e.target.value })}
          />
          <input
            placeholder="ラベル"
            maxLength={30}
            value={t.label}
            onChange={(e) => tile(i, { label: e.target.value })}
          />
          <button
            disabled={!i}
            onClick={() => {
              const tiles = layout.tiles.slice();
              [tiles[i - 1], tiles[i]] = [tiles[i], tiles[i - 1]];
              change({ ...layout, tiles });
            }}
          >
            前へ
          </button>
          <button
            onClick={() =>
              change({
                ...layout,
                tiles: layout.tiles.filter((_, j) => j !== i),
              })
            }
          >
            削除
          </button>
        </div>
      ))}
      <div className="studio-row">
        <button
          disabled={!arrays.length || layout.tiles.length >= 4}
          onClick={() =>
            change({
              ...layout,
              tiles: [
                ...layout.tiles,
                {
                  name: arrays[layout.tiles.length % arrays.length],
                  label: "",
                  mode: "bars",
                  color: ["#71a7ff", "#68d8c2", "#ddb074", "#cf93ff"][
                    layout.tiles.length
                  ],
                },
              ],
            })
          }
        >
          パネル追加
        </button>
        <button
          className="run"
          disabled={!layout.tiles.length}
          onClick={() => apply(layout)}
        >
          保存して表示
        </button>
        <button onClick={() => apply(empty)}>初期化</button>
      </div>
      {!arrays.length && <p>配列を使うコードを実行してください。</p>}
      <p role="alert">{msg}</p>
    </>
  );
}
export function useTiles() {
  return useBoard().tiles.length > 0;
}
export function Board({
  vars,
  event,
  Draw,
}: {
  vars: Variable[];
  event?: Event;
  Draw: (p: ViewProps) => React.JSX.Element;
}) {
  const { cols, tiles } = useBoard();
  const [free, toggle] = useState(false);
  const [positions, move] = useState<
    Record<number, { left: number; top: number }>
  >({});
  const [epoch, reset] = useState(0);
  const drag = useRef<{ x: number; y: number; id: number } | null>(null);
  return (
    <>
      <div className="sync-switch">
        <button aria-pressed={free} onClick={() => toggle(!free)}>
          自由配置
        </button>
        {free && (
          <>
            見出しをドラッグ・右下でサイズ変更
            <button
              onClick={() => {
                move({});
                reset(epoch + 1);
              }}
            >
              配置を戻す
            </button>
          </>
        )}
      </div>
      <div
        key={epoch + "-" + free}
        className={"sync-board" + (free ? " free" : "")}
        style={{
          gridTemplateColumns:
            "repeat(" + Math.min(cols, tiles.length) + ", minmax(0,1fr))",
        }}
      >
        {tiles.map(({ name, label, color, mode }, i) => {
          const v = vars.findLast((x) => x.name === name);
          const valid =
            v &&
            Array.isArray(v.value) &&
            (!(mode === "graph") ||
              (v.cols && v.cols * v.cols === v.value.length));
          return (
            <div
              key={i}
              style={
                {
                  ...(free
                    ? {
                        width: 278,
                        height: 202,
                        ...(positions[i] ?? {
                          left: 8 + (i % cols) * 286,
                          top: 8 + Math.floor(i / cols) * 210,
                        }),
                      }
                    : {}),
                  "--blue": color,
                  "--mint": color,
                  borderColor: color + "77",
                } as React.CSSProperties
              }
            >
              <b
                style={{ color }}
                tabIndex={free ? 0 : undefined}
                onPointerDown={(e) => {
                  if (!free) return;
                  const tile = e.currentTarget.parentElement!;
                  e.currentTarget.setPointerCapture(e.pointerId);
                  e.currentTarget.focus({ preventScroll: true });
                  drag.current = {
                    x: e.clientX - tile.offsetLeft,
                    y: e.clientY - tile.offsetTop,
                    id: i,
                  };
                }}
                onLostPointerCapture={() => (drag.current = null)}
                onPointerMove={(e) => {
                  const d = drag.current;
                  if (!free || d?.id !== i) return;
                  const left = Math.max(0, e.clientX - d.x),
                    top = Math.max(0, e.clientY - d.y);
                  move((p) => ({ ...p, [i]: { left, top } }));
                }}
              >
                {label || name} · {modes[mode]}
              </b>
              {valid ? (
                <Draw
                  v={v as ArrayVar}
                  mode={mode}
                  event={event}
                  info={overlay(vars)}
                />
              ) : (
                <small>
                  {v ? "配列の形状を確認してください" : name + " の宣言待ち"}
                </small>
              )}
            </div>
          );
        })}
      </div>
    </>
  );
}
