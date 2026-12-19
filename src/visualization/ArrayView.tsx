import { CollectionView, neighbors, scalarCollection } from "./CollectionView";
import { Lineage } from "./Lineage";
import { scratch } from "../samples";
import { Viewport } from "./Viewport";
import { Pseudo } from "./Pseudo";
import { editCell } from "../studio/Direct";
import { Board, useTiles } from "../studio/Board";
import { plotWindow, useFullPlot } from "./window";
import { equation } from "../explore/equation";
import { guide } from "../studio/guide";
import { Atlas } from "./Atlas";
import { methods } from "./infer";
import { Advanced, algorithms } from "./Advanced";
import { AccessMap } from "../explore/Tools";
import { Diagram } from "../inspector/Diagram";
import { current } from "../inspector/flow";
import { RecordView, Trie, Chain } from "./ExtraViews";
import { Companions } from "./Companions";
import { swapPosition, useMotion } from "./motion";
import { Structures } from "./LinkView";
import { knownDistance } from "./model";
import { CallTree } from "./CallTree";
import {
  cellText,
  edgeLabels,
  weightedRows,
  type State,
} from "../playback/types";
import { memo, useEffect, useRef, useState } from "react";
import {
  ChartColumn,
  ChevronDown,
  ScanLine,
  Maximize2,
  Minimize2,
} from "lucide-react";
import type { Variable, Event } from "../playback/types";
import { duration } from "../playback/history";
import { detail, labels } from "../playback/describe";
import { useSession } from "../store";
import {
  arrayFocus,
  colors,
  highlights,
  modes,
  overlay,
  type Mode,
  type ArrayVar,
  type ViewProps,
} from "./model";
import { Sequence } from "./Sequence";
import { CostStrip } from "./CostStrip";
import { Network } from "./Network";
import { Grid } from "./Grid";
import "./views.css";

// Unchanged bars keep their SVG nodes and event handlers during playback.
const Bar = memo(function Bar({
  index,
  name,
  scope,
  value,
  shown,
  cells,
  height,
  x,
  y,
  h,
  offset,
  rise,
  bw,
  gap,
  fill,
  active,
  outside,
}: {
  index: number;
  name: string;
  scope: number;
  value: number | string;
  shown: number;
  cells: boolean;
  height: number;
  x: number;
  y: number;
  h: number;
  offset: number;
  rise: number;
  bw: number;
  gap: number;
  fill: string;
  active: boolean;
  outside?: boolean;
}) {
  return (
    <g
      data-watch={index}
      onDoubleClick={() => editCell(name, scope, index)}
      onClick={() =>
        useSession
          .getState()
          .inspectHistory({ name: name, scope: scope, index })
      }
      style={{
        opacity: outside && !active ? 0.42 : 1,
        transform: "translate(" + (x + offset) + "px," + rise + "px)",
      }}
    >
      <title>
        {name}[{index}] = {value}　ダブルクリックで入力編集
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
        textLength={String(value).length * 10 > gap - 5 ? gap - 5 : undefined}
        lengthAdjust="spacingAndGlyphs"
        y={cells ? height / 2 + 5 : shown >= 0 ? y - 10 : y + h + 17}
      >
        {value}
      </text>
    </g>
  );
});
function Plot({ v, event: currentEvent, info, mode }: ViewProps) {
  const { reverse, undoStep, history, speed, animate, playing } = useSession();
  const backwards = reverse && playing;
  const event =
    backwards && undoStep ? history.events[undoStep - 1] : currentEvent;
  const cells = mode === "cells";
  const host = useRef<HTMLDivElement>(null);
  const [size, set] = useState({ w: 480, h: 180 });
  const [scroll, moveWindow] = useState(0),
    full = useFullPlot((s) => s.full);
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
  const [first, last] = plotWindow(a.length, scroll, size.w, gap, full);
  const visible = a.slice(first, last);
  const width = Math.max(size.w, gap * a.length + 40),
    height = Math.max(145, size.h - (width > size.w ? 10 : 0));
  const start = (width - gap * a.length) / 2;
  const max = Math.max(0, ...a),
    min = Math.min(0, ...a);
  const top = 56,
    bottom = height - 34 - (min < 0 ? 20 : 0);
  const scale = (bottom - top) / (max - min || 1);
  const zero = top + (max === 0 && min === 0 ? bottom - top : max * scale);
  const bw = Math.min(gap * (cells ? 0.86 : 0.67), cells ? 70 : 68);
  const time =
    animate &&
    playing &&
    (event?.kind === "ArraySwap" ||
      event?.kind === "ArrayWrite" ||
      event?.kind === "ArrayRemove") &&
    event.name === v.name
      ? Math.min(duration(event, speed) * 0.78, speed ? 390 / speed : 0)
      : 0;
  const { t } = useMotion(null, currentEvent?.step ?? 0, time);
  const transfer =
    !backwards && time && event?.kind === "ArrayWrite"
      ? event.flow?.inputs
          .map((o) => useSession.getState().history.events[o.step - 1])
          .find(
            (e) =>
              e?.kind === "ArrayRead" &&
              e.name === v.name &&
              e.value === event.value,
          )
      : undefined;
  useEffect(() => {
    const el = host.current;
    if (!el || !high.length || !playing) return;
    const pos = start + gap * (high[0] + 0.5);
    if (pos < el.scrollLeft + gap / 2 || pos > el.scrollLeft + size.w - gap / 2)
      el.scrollLeft = pos - size.w / 2;
  }, [event, playing, gap, high, size.w, start]);
  return (
    <div
      ref={host}
      className="plot"
      onScroll={(e) => moveWindow(e.currentTarget.scrollLeft)}
    >
      {!a.length ? (
        <div className="empty">空の配列　[ ]</div>
      ) : (
        <svg
          width={width}
          height={height}
          role="img"
          aria-label={v.name + " " + a.join(", ")}
        >
          {info.lo !== undefined &&
            info.hi !== undefined &&
            info.hi > info.lo && (
              <rect
                x={start + gap * info.lo}
                y={height / 2 - 44}
                width={gap * (info.hi - info.lo)}
                height="88"
                rx="8"
                fill="var(--mint)"
                fillOpacity=".05"
                stroke="var(--mint)"
                strokeDasharray="4 4"
              />
            )}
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
          {visible.map((value, j) => {
            const index = first + j;
            const { outside, hit } = arrayFocus(event, v.name, info, index);
            const active = high.includes(index) || hit;
            const fill = hit
              ? "var(--mint)"
              : active && event
                ? colors[event.kind]
                : outside
                  ? "#65728a"
                  : "var(--blue)";
            const prior =
              backwards && event?.kind === "ArrayWrite"
                ? (event.value ?? undefined)
                : Array.isArray(v.previous)
                  ? v.previous[index]
                  : undefined;
            const changing =
              time &&
              event?.kind === "ArrayWrite" &&
              index === event.index &&
              !transfer &&
              prior !== undefined;
            const shown = changing
              ? Math.min(max, Math.max(min, prior)) * (1 - t) + value * t
              : value;
            const h = cells
              ? Math.min(62, gap * 0.78)
              : Math.max(3, Math.abs(shown) * scale);
            const y = cells ? (height - h) / 2 : shown >= 0 ? zero - h : zero;
            const x = start + gap * (index + 0.5);
            const { offset, rise } =
              time && event?.kind === "ArraySwap"
                ? swapPosition(
                    index,
                    event.left,
                    event.right,
                    gap,
                    t,
                    (backwards ? -1 : 1) *
                      (cells ? Math.min(36, height / 5) : 15),
                  )
                : time && event?.kind === "ArrayRemove" && index >= event.index
                  ? {
                      offset:
                        (backwards ? (index === event.index ? 0 : -1) : 1) *
                        gap *
                        (1 - t),
                      rise: 0,
                    }
                  : time &&
                      event?.kind === "ArrayWrite" &&
                      event.index === index
                    ? {
                        offset:
                          transfer?.kind === "ArrayRead"
                            ? (transfer.index - index) * gap * (1 - t)
                            : 0,
                        rise: -14 * Math.sin(Math.PI * t),
                      }
                    : { offset: 0, rise: 0 };
            return (
              <Bar
                key={v.keys?.[index] ?? index}
                {...{
                  index,
                  name: v.name,
                  scope: v.scope,
                  value: cellText(v.type, value),
                  shown,
                  cells,
                  height,
                  x,
                  y,
                  h,
                  offset,
                  rise,
                  bw,
                  gap,
                  fill,
                  active,
                  outside,
                }}
              />
            );
          })}
          {visible.map((_, j) => {
            const i = first + j;
            const { label, hit } = arrayFocus(event, v.name, info, i);
            if (!label) return null;
            const tone = hit ? "var(--mint)" : "var(--yellow)";
            const y = cells ? height / 2 - 46 : 29;
            return (
              <g
                key={"label-" + i}
                transform={
                  "translate(" + (start + gap * (i + 0.5)) + " " + y + ")"
                }
              >
                <text
                  y="-9"
                  textAnchor="middle"
                  fill={tone}
                  fontSize="13"
                  textLength={label.length * 8 > gap - 6 ? gap - 6 : undefined}
                  lengthAdjust="spacingAndGlyphs"
                >
                  {label}
                </text>
                <path d="M -5 -4 L 5 -4 L 0 2 Z" fill={tone} />
              </g>
            );
          })}
          {visible.map((_, j) => {
            const i = first + j;
            return (
              <text
                key={i}
                textAnchor="middle"
                fontSize="12"
                x={start + gap * (i + 0.5)}
                y={cells ? height / 2 + 54 : height - 12}
                fill={
                  high.includes(i) && event ? colors[event.kind] : "#8b99b2"
                }
              >
                {"[" + i + "]"}
              </text>
            );
          })}
        </svg>
      )}
    </div>
  );
}

function InputRows({ v, event }: ViewProps) {
  const offsets = v.rowOffsets!;
  const [selected, pick] = useState<number>();
  const graph = v.type === "Vec<Vec<int>>" || v.type === weightedRows;
  const chosen =
    graph && selected !== undefined && selected < offsets.length - 1
      ? selected
      : undefined;
  const edges =
    chosen !== undefined
      ? neighbors(v.value, offsets, chosen, v.type === weightedRows ? 2 : 1)
      : undefined;
  const active = highlights(event, v.name);
  return (
    <div className="input-rows" aria-label="入力配列の行">
      {edges && (
        <div className="neighbor-summary">
          <button onClick={() => pick(undefined)}>選択解除</button>頂点 {chosen}
          　入辺 {edges.incoming.length} · 出辺 {edges.outgoing.length}　入辺元
          [{edges.incoming.join(", ")}]
        </div>
      )}
      {offsets.slice(1).map((end, row) => {
        const start = offsets[row];
        const values = v.value.slice(start, end);
        const pairs = v.type === weightedRows;
        const cells = pairs ? edgeLabels(values) : values;
        return (
          <div key={row}>
            {graph ? (
              <button
                aria-label={"頂点 " + row + " の入出辺"}
                aria-pressed={chosen === row}
                onClick={() => pick(chosen === row ? undefined : row)}
              >
                [{row}] · {cells.length}
              </button>
            ) : (
              <small>[{row}]</small>
            )}
            {start === end ? (
              <i>空</i>
            ) : (
              cells.map((n, i) => (
                <span
                  key={i}
                  className={
                    (chosen !== undefined &&
                      (row === chosen ||
                        values[i * (pairs ? 2 : 1)] === chosen)) ||
                    active.some(
                      (index) =>
                        Math.floor((index - start) / (pairs ? 2 : 1)) === i,
                    )
                      ? "reading"
                      : ""
                  }
                  title={v.name + "[" + row + "][" + i + "]"}
                >
                  {typeof n === "string" ? n : cellText(v.type, n)}
                </span>
              ))
            )}
          </div>
        );
      })}
    </div>
  );
}
function Drawing(props: ViewProps) {
  if (
    (props.mode === "cells" || props.mode === "record") &&
    scalarCollection(props.info.kind, props.v.type)
  )
    return (
      <CollectionView
        key={props.v.name}
        {...props}
        inspect={(index) =>
          useSession
            .getState()
            .inspectHistory({ name: props.v.name, scope: props.v.scope, index })
        }
      />
    );
  if (props.v.rowOffsets && props.mode === "cells")
    return <InputRows key={props.v.name} {...props} />;
  switch (props.mode) {
    case "access":
      return <AccessMap v={props.v} />;
    case "record":
      return <RecordView {...props} />;
    case "trie":
      return <Trie {...props} />;
    case "chain":
      return <Chain {...props} />;
    case "bars":
    case "cells":
      return <Plot {...props} />;
    case "stack":
    case "queue":
    case "list":
      return <Sequence {...props} />;
    case "heap":
    case "linked":
    case "forest":
      return <Structures {...props} />;
    case "tree":
    case "graph":
      return <Network {...props} />;
    default:
      return <Grid {...props} />;
  }
}

function summary({ v, event, info, mode }: ViewProps) {
  const notes: string[] = [];
  if (info.target !== undefined && mode !== "linked")
    notes.push("探索値 " + info.target);
  if (info.matched !== undefined)
    notes.push("一致済み " + info.matched + " 記号");
  if (info.chosen.length)
    notes.push(
      "採用 " +
        info.chosen.length +
        " 辺　重み " +
        info.chosen.reduce((sum, i) => sum + (v.value[i] ?? 0), 0),
    );
  if (info.lo !== undefined && info.hi !== undefined)
    notes.push("範囲 [" + info.lo + ", " + info.hi + ")");
  if (
    info.found !== undefined &&
    info.found >= 0 &&
    info.found < v.value.length
  )
    notes.push("一致 [" + info.found + "]");
  if (mode === "graph" || mode === "maze" || mode === "tree") {
    if (info.total !== undefined) notes.push("合計 " + info.total);
    if (info.order.length) notes.push("順序 " + info.order.join(" → "));
    if (info.current !== undefined && !info.spanning.length)
      notes.push(
        mode === "maze" && v.cols
          ? "現在 [" +
              Math.floor(info.current / v.cols) +
              "][" +
              (info.current % v.cols) +
              "]"
          : "現在 " + info.current,
      );
    if (info.seen.length)
      notes.push(
        "訪問 " + info.seen.filter(Boolean).length + " / " + info.seen.length,
      );
    if (
      mode === "maze" &&
      info.goal !== undefined &&
      knownDistance(info, info.goal)
    )
      notes.push("距離 " + info.distance[info.goal]);
    if (info.frontier.length && !info.path.length)
      notes.push("待機 [" + info.frontier.join(", ") + "]");
    if (
      mode === "graph" &&
      info.distance.length > 0 &&
      info.goal !== undefined &&
      knownDistance(info, info.goal)
    )
      notes.unshift("ゴールまで " + info.distance[info.goal]);
    if (mode === "maze" && info.path.length)
      notes.push("経路 " + info.path.length + " マス");
    else if (info.path.length)
      notes.push(
        "経路 " +
          info.path.map((i) => (mode === "tree" ? v.value[i] : i)).join(" → "),
      );
  }
  if (event?.kind === "Comparison" && highlights(event, v.name).length)
    notes.push(
      event.lhs + " " + event.op + " " + event.rhs + " → " + event.result,
    );
  if (event?.kind === "ArraySwap" && v.name === event.name)
    notes.push(
      cellText(v.type, v.value[event.right]) +
        " ↔ " +
        cellText(v.type, v.value[event.left]),
    );
  if (mode === "grid" && event?.kind === "ArrayWrite" && event.name === v.name)
    notes.push("破線は更新前の参照");
  if (mode === "grid" || mode === "heat")
    notes.push(
      v.cols
        ? v.value.length / v.cols + " 行 × " + v.cols + " 列"
        : "正方形に折り返し",
    );
  if (event?.kind === "Output") return "";
  return notes.join("　·　");
}
export function ArrayView({
  calls,
  vars,
  event,
}: {
  calls: State["calls"];
  vars: Variable[];
  event?: Event;
}) {
  const tiled = useTiles();
  const [hideBoard, hide] = useState(false);
  const sample = useSession((s) => s.sample);
  useEffect(() => hide(false), [tiled, sample]);
  const { views, source, history, selection } = useSession();
  const scalar =
    !history.tree.hasArrays && !history.tree.nodes.length && vars.length > 0;
  const frame =
    views.instances.get(calls.at(-1)?.entry.id ?? 0) ??
    views.frames.get(calls.at(-1)?.entry.function ?? "main");
  const spec = frame?.primary;
  const [manualTree, showTree] = useState<boolean | undefined>();
  const tree = history.tree;
  const hasCalls = tree.nodes.length > 0;
  const showCalls =
    hasCalls &&
    (manualTree ??
      (!views.primary?.fields.atlas &&
        tree.automatic &&
        spec?.origin !== "comment" &&
        spec?.origin !== "gui"));
  const [choice, select] = useState("");
  const [override, setMode] = useState<Mode | "">("");
  const [multi, setMulti] = useState<"auto" | "all" | "off">("auto");
  const [evidence, explain] = useState(false);
  const [tips, setTips] = useState(false);
  const [expanded, expand] = useState(false);
  useEffect(() => {
    explain(false);
    showTree(undefined);
    select("");
    setMode("");
  }, [source, views]);
  useEffect(() => {
    if (selection) expand(false);
  }, [selection]);
  const arrays = vars.filter(
    (v, i): v is ArrayVar =>
      Array.isArray(v.value) &&
      vars.findLastIndex((w) => w.name === v.name) === i,
  );
  const v =
    arrays.find((v) => v.name === choice) ??
    arrays.find((v) => v.name === spec?.name) ??
    arrays.find((v) => highlights(event, v.name).length) ??
    arrays[0];
  const bound = v && !v.rowOffsets ? frame?.byName.get(v.name) : undefined;
  const mode =
    override ||
    (v?.rowOffsets || v?.type === "Vec<char>"
      ? "cells"
      : bound?.mode || (v?.cols ? "grid" : "bars"));
  const info = overlay(vars, bound);
  const algo =
    !v?.rowOffsets &&
    !override &&
    bound?.origin === "auto" &&
    Object.hasOwn(algorithms, bound.fields.algorithm)
      ? bound.fields.algorithm
      : undefined;
  const formula = equation(history, event);
  const accumulator = vars.findLast(
    (v) => v.name === bound?.fields.accumulator,
  );
  const context = accumulator
    ? accumulator.name + " = " + accumulator.value
    : v && !algo
      ? summary({ v, event, mode, info })
      : "";
  const color = event ? (colors[event.kind] ?? "var(--muted)") : "var(--muted)";
  const text =
    event &&
    v?.cols &&
    (event.kind === "ArrayRead" || event.kind === "ArrayWrite") &&
    event.name === v.name
      ? v.name +
        "[" +
        Math.floor(event.index / v.cols) +
        "][" +
        (event.index % v.cols) +
        "] " +
        (event.kind === "ArrayWrite" ? "← " : "= ") +
        (event.value === null ? "削除" : cellText(v.type, event.value))
      : event
        ? detail(event)
        : "";
  return (
    <section className={"visual" + (expanded ? " expanded-view" : "")}>
      <div className="panelhead">
        {tiled ? (
          <button className="tree-switch" onClick={() => hide(!hideBoard)}>
            {hideBoard ? "同期表示" : "単独表示"}
          </button>
        ) : (
          <ChartColumn size={17} />
        )}
        <span className="view-title">
          {showCalls
            ? tree.recursive
              ? "再帰ツリー"
              : "呼び出しツリー"
            : scalar
              ? "データフロー"
              : "可視化"}
        </span>
        {hasCalls && tree.hasArrays && (
          <button
            className="tree-switch"
            aria-pressed={showCalls}
            onClick={() => showTree(!showCalls)}
            title="関数の呼び出しと配列の表示を切り替え"
          >
            {showCalls ? "配列を表示" : "ツリーを表示"}
          </button>
        )}
        {!showCalls && v && (
          <label className="choose">
            <span>{v.name}</span>
            <ChevronDown size={14} />
            <select
              aria-label="対象変数"
              title="対象変数"
              value={choice}
              onChange={(e) => {
                select(e.target.value);
                setMode("");
              }}
            >
              <option value="">自動選択</option>
              {arrays.map((a) => (
                <option key={a.name} value={a.name}>
                  {a.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <span className="spacer" />
        {!showCalls && arrays.length > 1 && (
          <button
            className="aux-toggle"
            title="補助配列の表示を切り替え（自動・すべて・非表示）"
            onClick={() =>
              setMulti(
                multi === "auto" ? "all" : multi === "all" ? "off" : "auto",
              )
            }
          >
            {multi === "auto"
              ? "同時表示"
              : multi === "all"
                ? "全配列"
                : "単独"}
          </button>
        )}
        {showCalls ? (
          <button
            className="inference"
            aria-label="判定根拠"
            aria-expanded={evidence}
            onClick={() => explain(!evidence)}
            title={tree.evidence}
          >
            {tree.pattern}
          </button>
        ) : (
          v && (
            <button
              aria-label="判定根拠"
              aria-expanded={evidence}
              onClick={() => explain(!evidence)}
              className="inference"
              title={
                override
                  ? "表示を手動で固定しています"
                  : (bound?.reason ?? "構造を特定できないため配列の形で表示")
              }
            >
              {override
                ? "手動"
                : bound?.origin === "gui"
                  ? "役割指定"
                  : bound?.origin === "comment"
                    ? "@viz"
                    : bound
                      ? (methods[bound.fields.method] ?? "自動判定")
                      : "配列表示"}
            </button>
          )
        )}
        {!showCalls && !scalar && (
          <label className="choose layout">
            <span>
              {algo
                ? algorithms[algo]
                : info.segment && !override
                  ? "セグメント木"
                  : info.red.length && !override
                    ? "赤黒木"
                    : v?.rowOffsets && mode === "cells"
                      ? "行別表示"
                      : modes[mode]}
            </span>
            <ChevronDown size={14} />
            <select
              aria-label="表示方法"
              title="表示方法"
              value={override}
              onChange={(e) => setMode(e.target.value as Mode | "")}
            >
              <option value="">自動選択</option>
              {Object.entries(modes).map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          </label>
        )}
        <button
          className="coach"
          title="操作と目的の解説"
          aria-pressed={tips}
          onClick={() => setTips(!tips)}
        >
          解説
        </button>
        <button
          title={expanded ? "元のサイズに戻す" : "可視化を拡大"}
          onClick={() => expand(!expanded)}
        >
          {expanded ? <Minimize2 size={16} /> : <Maximize2 size={16} />}
        </button>
      </div>
      <Pseudo
        event={event}
        binding={bound ?? spec}
        sample={sample}
        source={source}
      />
      {(!tiled || hideBoard) && (
        <Lineage
          key={sample + "-" + v?.name + "-" + v?.scope}
          v={v}
          auto={
            sample >= scratch &&
            !algo &&
            !bound?.fields.method &&
            !tiled &&
            !showCalls
          }
        />
      )}
      {formula && (
        <div className="equation" title={event?.flow?.expression}>
          {formula}
        </div>
      )}
      {tips && (
        <div className="coach-note">
          <b>{event?.line ?? 1} 行</b>　{guide(history, event, bound ?? spec)}
        </div>
      )}
      {showCalls && evidence && (
        <div className="view-evidence">{tree.evidence}</div>
      )}
      {!showCalls && v && evidence && (
        <div className="view-evidence">
          <b>
            {override
              ? "手動"
              : algo
                ? algorithms[algo]
                : (methods[bound?.fields.method ?? ""] ?? modes[mode])}
          </b>
          　
          {override
            ? "表示方法を手動で指定しています"
            : (bound?.reason ?? "専用表示の根拠が不足しています")}
        </div>
      )}
      <Viewport expanded={expanded} key={sample}>
        {tiled && !hideBoard ? (
          <Board vars={vars} event={event} Draw={Drawing} />
        ) : showCalls ? (
          <CallTree calls={calls} />
        ) : (
          <>
            {v && algo && bound?.fields.atlas ? (
              <Atlas
                {...{ v, vars, mode, event, info, fields: bound.fields }}
              />
            ) : v && algo && bound ? (
              <Advanced
                key={algo}
                v={v}
                vars={vars}
                fields={bound.fields}
                mode={mode}
                event={event}
                info={info}
              />
            ) : v ? (
              <Drawing
                key={v.name + v.scope + mode}
                v={v}
                mode={mode}
                event={event}
                info={info}
              />
            ) : scalar && event ? (
              <Diagram
                compact
                root={current(history, event.step, history.at(event.step))}
              />
            ) : (
              <div className="empty">
                <ScanLine size={24} />
                変数の作成を待っています
              </div>
            )}
            {v &&
              (mode === "graph" || mode === "maze") &&
              info.distance.length > 0 && (
                <CostStrip info={info} event={event} />
              )}
            {v &&
              (!algo || multi === "all") &&
              multi !== "off" &&
              arrays.length > 1 && (
                <Companions
                  arrays={arrays}
                  main={v}
                  vars={vars}
                  event={event}
                  binding={bound}
                  all={multi === "all"}
                  select={(name) => {
                    select(name);
                    setMode("");
                  }}
                />
              )}
            <div className="legend">
              <div className="instruction" style={{ color }}>
                {event ? (
                  <>
                    <strong>{labels[event.kind]}</strong>
                    <code title={text}>{text}</code>
                  </>
                ) : (
                  "実行待ち"
                )}
              </div>
              <span className="spacer" />
              {scalar ? (
                <span className="muted">選択して入力元へ</span>
              ) : context ? (
                <code className="context" title={context}>
                  {context}
                </code>
              ) : (
                <span className="key">
                  <i />
                  通常
                  <i className="yellow" />
                  比較
                  <i className="red" />
                  交換
                  <i className="purple" />
                  更新
                </span>
              )}
            </div>
          </>
        )}
      </Viewport>
    </section>
  );
}
