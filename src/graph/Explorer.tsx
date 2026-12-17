import { FlowCompare } from "./FlowCompare";
import { Writeback } from "./WritebackPanel";
import { useEditor } from "./useEditor";
import { useEffect, useRef, useState, useMemo } from "react";
import {
  X,
  Play,
  Pause,
  SkipBack,
  SkipForward,
  ChevronLeft,
  ChevronRight,
  Waypoints,
} from "lucide-react";
import {
  algorithms,
  example,
  fromCode,
  search,
  type Algorithm,
  type Graph,
} from "./search";
import { Diagram } from "./Diagram";
import { useSession } from "../store";
import "./graph.css";

export function Explorer({
  close,
  graph,
  setGraph,
}: {
  close: () => void;
  graph: Graph;
  setGraph: (g: Graph) => void;
}) {
  const [flow, changeMode] = useState(false);
  const animate = useSession((s) => s.animate);
  const modal = useRef<HTMLDialogElement>(null);
  const [pair, choose] = useState<Algorithm[]>(["bfs", "dijkstra"]);
  const [tick, setTick] = useState(0),
    [playing, play] = useState(false),
    [speed, rate] = useState(1);

  const binary = pair.includes("zeroOne");
  const traces = useMemo(
    () => pair.map((a) => search(graph, a, binary)),
    [graph, pair, binary],
  );
  const end = Math.max(...traces.map((t) => t.length)) - 1;
  const seek = (at: number) => {
    play(false);
    setTick(at);
  };
  const [instant, refresh] = useState(false);
  useEffect(() => {
    if (instant) {
      play(false);
      setTick(end);
    }
  }, [instant, graph, end, pair]);
  const editor = useEditor(graph, setGraph, () => seek(0));
  const { change, error, report } = editor;
  useEffect(() => {
    const el = modal.current!;
    el.showModal();
    return () => el.close();
  }, []);
  useEffect(() => {
    if (!playing) return;
    const timer = setTimeout(
      () => (tick === end ? play(false) : setTick(tick + 1)),
      850 / speed,
    );
    return () => clearTimeout(timer);
  }, [playing, tick, speed, end]);
  function read() {
    const { history, views } = useSession.getState();
    try {
      change(fromCode(history.events, views.primary));
    } catch (e) {
      report((e as Error).message);
    }
  }
  return (
    <dialog
      ref={modal}
      className="explorer"
      aria-label="グラフ探索の比較"
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
    >
      <div className="g-row g-head">
        <Waypoints size={21} color="var(--mint)" />
        <strong>{flow ? "最大流の比較" : "グラフ探索の比較"}</strong>
        <button
          onClick={() => {
            play(false);
            changeMode(!flow);
          }}
        >
          {flow ? "探索とグラフ編集" : "最大流を比較"}
        </button>
        {!flow && (
          <>
            <label title="頂点をドラッグして移動できます。重みは辺の編集で変更します">
              <input
                type="checkbox"
                checked={instant}
                onChange={(e) => refresh(e.target.checked)}
              />{" "}
              編集後に結果を表示
            </label>
            <span className="spacer" />
            <button onClick={read} title="実行履歴からグラフの初期値をコピー">
              コードから読込
            </button>
            {!binary && (
              <Writeback
                key={JSON.stringify(graph.weights)}
                graph={graph}
                leave={close}
                report={report}
              />
            )}
            <button onClick={() => change(example())}>例に戻す</button>
          </>
        )}
        <span className="spacer" />
        <button onClick={close} aria-label="閉じる">
          <X size={18} />
        </button>
      </div>
      {flow ? (
        <FlowCompare graph={graph} />
      ) : (
        <>
          <div className="g-row g-setup">
            {(["start", "goal"] as const).map((key) => (
              <label key={key}>
                {key === "start" ? "始点" : "終点"}{" "}
                <select
                  value={graph[key]}
                  onChange={(e) =>
                    change({ ...graph, [key]: Number(e.target.value) })
                  }
                >
                  {graph.points.map((_, i) => (
                    <option key={i}>{i}</option>
                  ))}
                </select>
              </label>
            ))}
            {editor.toolbar}
          </div>
          {!error && (
            <div className="g-hint">
              {binary
                ? "両側の辺のコストを変換　入力 1 → 0、2〜99 → 1（辺なしはそのまま）　"
                : ""}
              {editor.hint}
            </div>
          )}
          {error && (
            <div role="alert" className="error">
              {error}
            </div>
          )}
          <div className="g-pair">
            {traces.map((trace, i) => {
              const f = trace[Math.min(tick, trace.length - 1)];
              const side = i ? "右" : "左";
              return (
                <article key={i}>
                  <div className="g-row">
                    <select
                      aria-label={side + "の手法"}
                      value={pair[i]}
                      onChange={(e) => {
                        seek(0);
                        choose(
                          pair.map((a, j) =>
                            i === j ? (e.target.value as Algorithm) : a,
                          ),
                        );
                      }}
                    >
                      {Object.entries(algorithms).map(([k, title]) => (
                        <option key={k} value={k}>
                          {title}
                        </option>
                      ))}
                    </select>
                    <span className="spacer" />
                    <span
                      className="g-result"
                      style={{
                        color: f.done
                          ? f.path.length
                            ? "var(--mint)"
                            : "var(--red)"
                          : "var(--muted)",
                      }}
                    >
                      {f.done
                        ? f.path.length
                          ? "到達"
                          : "到達不能"
                        : tick
                          ? "探索中"
                          : "待機中"}
                    </span>
                  </div>
                  <Diagram
                    ms={animate && playing ? 700 / speed : 0}
                    editor={editor}
                    graph={graph}
                    frame={f}
                    binary={binary}
                    id={"search" + i}
                  />
                  <div className="g-stats">
                    {[
                      "訪問回数",
                      "経路の辺数",
                      binary ? "変換後の合計" : "重みの合計",
                    ].map((label, k) => (
                      <span key={k}>
                        {label}
                        <b>
                          {
                            [
                              f.order.length,
                              f.path.length ? f.path.length - 1 : "—",
                              f.cost ?? "—",
                            ][k]
                          }
                        </b>
                      </span>
                    ))}
                  </div>
                  <div className="g-detail">
                    <span>訪問順</span>
                    <code>{f.order.join(" → ") || "—"}</code>
                    <span>{f.done ? "経路" : "次の候補"}</span>
                    <code
                      style={{
                        color: f.done ? "var(--mint)" : "var(--purple)",
                      }}
                    >
                      {f.done
                        ? f.path.join(" → ") || "なし"
                        : f.frontier.join("  ")}
                    </code>
                  </div>
                </article>
              );
            })}
          </div>
          <div className="g-row g-key">
            <span style={{ color: "var(--yellow)" }}>● 現在位置</span>
            <span style={{ color: "var(--purple)" }}>● 候補</span>
            <span style={{ color: "var(--blue)" }}>● 訪問済み</span>
            <span style={{ color: "var(--mint)" }}>● 経路</span>
          </div>
          <div className="g-row g-controls">
            <button onClick={() => seek(0)} title="先頭">
              <SkipBack size={16} />
            </button>
            <button
              disabled={!tick}
              onClick={() => seek(tick - 1)}
              title="前へ"
            >
              <ChevronLeft size={16} />
            </button>
            <button
              className="play"
              onClick={() => {
                if (!playing && tick === end) setTick(0);
                play(!playing);
              }}
            >
              {playing ? <Pause size={16} /> : <Play size={16} />}
              {playing ? "一時停止" : "再生"}
            </button>
            <button
              disabled={tick === end}
              onClick={() => seek(tick + 1)}
              title="次へ"
            >
              <ChevronRight size={16} />
            </button>
            <button onClick={() => seek(end)} title="末尾">
              <SkipForward size={16} />
            </button>
            <input
              type="range"
              min="0"
              max={end}
              value={tick}
              aria-label="訪問ステップ"
              onChange={(e) => seek(Number(e.target.value))}
            />
            <code>
              {tick} / {end}
            </code>
            <select
              value={speed}
              aria-label="比較の再生速度"
              onChange={(e) => rate(Number(e.target.value))}
            >
              {[0.5, 1, 2, 4].map((v) => (
                <option key={v} value={v}>
                  {v}×
                </option>
              ))}
            </select>
          </div>
        </>
      )}
    </dialog>
  );
}
