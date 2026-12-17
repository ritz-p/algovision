import { Debugger } from "./components/Debugger";
import { Files } from "./editor/Files";
import { recover } from "./editor/recovery";
import { Catalog } from "./studio/Catalog";
import { WatchLine } from "./explore/WatchLine";
import { Direct } from "./studio/Direct";
import { Studio } from "./studio/Studio";
import { ConditionButton } from "./explore/Tools";
import { currentLine } from "./editor/CodeEditor";
import { Inspector } from "./inspector/Inspector";
import type { Target } from "./inspector/flow";
import { Network } from "lucide-react";
import { Explorer } from "./graph/Explorer";
import { example } from "./graph/search";

import { Compare } from "./comparison/Compare";
import { Columns2 } from "lucide-react";
import { createRoot } from "react-dom/client";
import { useState, useEffect, useMemo } from "react";
import {
  BookOpen,
  FileCode2,
  ChevronDown,
  RotateCcw,
  Play,
  Square,
  Settings2,
  Search,
  CircleCheck,
  Activity,
  Code2,
} from "lucide-react";
import { useSession } from "./store";
import { samples, scratch } from "./samples";
import { Stdin } from "./components/Stdin";
import { CodeEditor, find } from "./editor/CodeEditor";
import { ArrayView } from "./visualization/ArrayView";
import { Variables, Console } from "./components/Panels";
import { Transport } from "./components/Transport";
import { Divider } from "./components/Divider";
import "./style.css";

function Header({ compare }: { compare: (graph: boolean) => void }) {
  const {
    sample,
    inputs,
    auto,
    setAuto,
    source,
    edit,
    load,
    run,
    stop,
    busy,
    playing,
    step,
    animate,
    font,
  } = useSession();
  const { mode, tabs } = useSession();
  const [open, settings] = useState(false);
  function reset() {
    if (
      window.confirm(
        "このサンプルの編集内容と標準入力を破棄して初期状態に戻しますか？",
      )
    ) {
      edit(samples[sample].source, "");
      void run(true);
    }
  }
  return (
    <header>
      <div className="brand">
        <span className="mark">
          <i />
          <i />
          <i />
        </span>
        algovision
      </div>
      <nav className="modes" aria-label="作業モード">
        {(["学習", "デバッグ"] as const).map((label) => (
          <button
            key={label}
            aria-pressed={mode === label}
            onClick={() => useSession.setState({ mode: label })}
          >
            {label}
          </button>
        ))}
        <label className="choose">
          <Columns2 size={14} />
          比較
          <ChevronDown size={12} />
          <select
            aria-label="比較"
            disabled={busy}
            value=""
            onChange={(e) => compare(e.target.value === "graph")}
          >
            <option value="" disabled>
              比較を選択
            </option>
            <option value="code">コード比較</option>
            <option value="graph">グラフ比較</option>
          </select>
        </label>
      </nav>
      {mode === "学習" ? (
        <>
          <Catalog />
          <label className="choose sample">
            <BookOpen size={16} />
            {samples[sample]?.name ?? "教材を選択"}
            <ChevronDown size={15} />
            <select
              title="サンプルを選択"
              aria-label="サンプル"
              value={sample > scratch ? -1 : sample}
              onChange={(e) => load(Number(e.target.value))}
            >
              {sample > scratch && (
                <option disabled value={-1}>
                  教材を選択
                </option>
              )}
              {samples.map((s, i) => (
                <option key={i} value={i}>
                  {s.name}
                </option>
              ))}
            </select>
          </label>
          <button
            title="サンプルを初期状態に戻す"
            disabled={
              sample > scratch ||
              (source === samples[sample].source && !inputs[sample])
            }
            onClick={reset}
          >
            <RotateCcw size={15} />
          </button>
        </>
      ) : (
        <span className="debug-file">
          {samples[sample]?.file ?? tabs.find((t) => t.slot === sample)?.name}
        </span>
      )}
      <button
        className="scratch-button"
        onClick={() => load(scratch)}
        title="自由入力の下書きを開く"
        aria-pressed={sample === scratch}
      >
        <FileCode2 size={15} />
        自由入力
      </button>
      <span className="spacer" />
      <Studio />
      <label
        className="preview-control"
        title="編集後 0.75 秒でコードを評価し、途中の状態を表示"
      >
        <input
          type="checkbox"
          checked={auto}
          onChange={(e) => setAuto(e.target.checked)}
        />
        自動解析
      </label>
      <button
        title="先頭から実行 (F5)"
        className="run"
        disabled={busy}
        onClick={() => void run()}
      >
        <Play size={15} fill="currentColor" />
        実行<kbd>F5</kbd>
      </button>
      <button
        title="停止 (Shift + F5)"
        className="stop"
        disabled={!busy && !playing && !step}
        onClick={stop}
      >
        <Square size={13} fill="currentColor" />
        停止
      </button>
      <button
        className="settings"
        title="表示設定"
        onClick={() => settings(!open)}
      >
        <Settings2 size={18} />
      </button>
      {open && (
        <>
          <div className="backdrop" onClick={() => settings(false)} />
          <aside>
            <label>
              フォントサイズ
              <select
                value={font}
                onChange={(e) => {
                  localStorage.font = e.target.value;
                  useSession.setState({ font: Number(e.target.value) });
                }}
              >
                {[12, 13, 14, 15, 16, 17, 18, 20, 22, 24].map((n) => (
                  <option key={n} value={n}>
                    {n} px
                  </option>
                ))}
              </select>
            </label>
            <label>
              アニメーション
              <input
                type="checkbox"
                checked={animate}
                onChange={(e) => {
                  localStorage.motion = e.target.checked ? "on" : "off";
                  useSession.setState({ animate: e.target.checked });
                }}
              />
            </label>
            <small>
              Space　再生 / 一時停止
              <br />← →　ステップ移動
              <br />
              Shift + ← →　行移動
              <br />
              F9　停止位置を切り替え
              <br />
              Shift + F5　停止
              <br />
              Ctrl + F / H　検索 / 置換
            </small>
          </aside>
        </>
      )}
    </header>
  );
}
function App() {
  const {
    sample,
    source,
    history,
    step,
    playing,
    busy,
    error,
    breaks,
    stoppedAt,
    clearBreaks,
  } = useSession();
  const state = useMemo(() => history.at(step), [history, step]);
  const event = history.events[step - 1];
  const selection = useSession((s) => s.selection);
  const [graph, setGraph] = useState(example),
    [exploring, explore] = useState(false);
  const { comparing, setComparing, studioOpen } = useSession();
  const [inspect, openInspector] = useState<{ initial?: Target }>();
  useEffect(() => openInspector(undefined), [history, comparing]);
  const [cursor, position] = useState("行 1  列 1");
  const [left, width] = useState(0.49),
    [upper, height] = useState(0.8),
    [chart, chartHeight] = useState(0.735);
  useEffect(() => {
    if (useSession.getState().auto) void useSession.getState().run(true);
    function handle(e: KeyboardEvent) {
      if (
        useSession.getState().comparing ||
        document.querySelector("dialog[open]")
      )
        return;
      const s = useSession.getState();
      if (e.key === "F5") {
        e.preventDefault();
        if (e.shiftKey) s.stop();
        else void s.run();
        return;
      }
      if (
        (e.target as HTMLElement).closest(
          "input,textarea,select,.monaco-editor",
        )
      )
        return;
      if (
        e.code === "Space" &&
        (e.target as HTMLElement).closest("button") &&
        (e.target as HTMLElement).matches(":focus-visible")
      )
        return;
      if (e.code === "Space") {
        e.preventDefault();
        s.toggle();
      }
      if (["ArrowLeft", "ArrowRight"].includes(e.key)) {
        const d = e.key === "ArrowLeft" ? -1 : 1;
        if (e.shiftKey) s.seek(s.history.line(s.step, d));
        else s.move(d);
      }
    }
    window.addEventListener("keydown", handle);
    return () => window.removeEventListener("keydown", handle);
  }, []);
  const status = error
    ? "エラー"
    : busy
      ? "解析中"
      : playing
        ? "再生中"
        : event?.kind === "ExecutionFinished"
          ? "完了"
          : step
            ? "一時停止中"
            : "待機中";
  return (
    <main
      onPointerDown={(e) => {
        if (
          !(e.target as HTMLElement).closest(
            "button,input,textarea,select,.monaco-editor",
          )
        )
          (document.activeElement as HTMLElement)?.blur();
      }}
    >
      <Header
        compare={(graph) => {
          explore(graph);
          setComparing(true);
        }}
      />
      {comparing && !studioOpen && exploring && (
        <Explorer
          graph={graph}
          setGraph={setGraph}
          close={() => setComparing(false)}
        />
      )}
      {comparing && !studioOpen && !exploring && (
        <Compare close={() => setComparing(false)} />
      )}
      <div
        className="work"
        style={{
          gridTemplateRows:
            "minmax(0,1fr) 1px clamp(" +
            (selection ? "142" : "88") +
            "px," +
            (1 - upper) * 100 +
            "%,230px)",
        }}
      >
        <div
          className="panes"
          style={{ gridTemplateColumns: left * 100 + "% 1px minmax(0,1fr)" }}
        >
          <section className="source">
            <Files />
            <Debugger />
            <div className="tabs">
              <div className="tab active filename">
                <Code2 size={17} />
                {samples[sample]?.file ?? "Rust"}
                {samples[sample] && source !== samples[sample].source
                  ? " •"
                  : ""}
              </div>
              <span className="spacer" />
              <button
                title="行番号または F9 で停止位置を指定。クリックですべて解除"
                onClick={clearBreaks}
                style={{
                  color: breaks[sample].length ? "var(--red)" : undefined,
                }}
              >
                ● {breaks[sample].length || "F9"}
              </button>
              <button
                className="open-inspector"
                disabled={!history.events.length}
                onClick={() => openInspector({})}
                title="値の依存関係・メモリ・実行の解説"
              >
                <Network size={15} />
                解析ビュー
              </button>
              <ConditionButton />
              <button
                title="カーソル行の実行履歴（Alt + クリック）"
                aria-label="行履歴"
                onClick={() =>
                  useSession.getState().inspectHistory({ line: currentLine() })
                }
              >
                行履歴
              </button>
              <button title="検索 (Ctrl + F)" onClick={find}>
                <Search size={16} />
              </button>
            </div>
            <WatchLine vars={state.vars} />
            <CodeEditor
              key={"code-" + sample}
              line={event?.line}
              onCursor={position}
            />
            <Stdin key={sample} />
          </section>
          <Divider
            vertical
            resize={(v) => width(Math.max(0.33, Math.min(0.62, v)))}
          />
          <div
            className="right"
            style={{
              gridTemplateRows:
                "clamp(205px," +
                chart * 100 +
                "%,calc(100% - 105px)) 1px minmax(0,1fr)",
            }}
          >
            <ArrayView
              calls={state.calls}
              key={sample}
              vars={state.vars}
              event={event}
            />
            <Divider
              resize={(v) => chartHeight(Math.max(0.36, Math.min(0.8, v)))}
            />
            <Variables
              trace={(initial) => openInspector({ initial })}
              calls={state.calls}
              vars={state.vars}
              step={step}
            />
          </div>
        </div>
        <Divider resize={(v) => height(Math.max(0.65, Math.min(0.9, v)))} />
        <Console state={state} />
      </div>
      {inspect && !comparing && (
        <Inspector
          state={state}
          initial={inspect.initial}
          close={() => openInspector(undefined)}
        />
      )}
      <Direct />
      <Transport />
      <div className="status">
        <span className={error ? "error" : "success"}>
          <Activity size={14} />
          {stoppedAt
            ? useSession.getState().hits.includes(step)
              ? "条件成立で停止"
              : "ブレークポイントで停止"
            : status}
        </span>
        {event && <span>実行位置　{event.line} 行目</span>}
        <span className="spacer" />
        <span>{cursor}</span>
        <span>UTF-8</span>
        <span>
          <CircleCheck size={13} />
          Rust サブセット
        </span>
      </div>
    </main>
  );
}
void recover().then(() =>
  createRoot(document.getElementById("root")!).render(<App />),
);
