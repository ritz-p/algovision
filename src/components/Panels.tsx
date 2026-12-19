import { diagnosis } from "../editor/diagnosis";
import { Scale } from "./Scale";
import { Complexity } from "../comparison/Complexity";
import { Changes } from "../explore/Tools";
import { History as HistoryIcon } from "lucide-react";
import type { Target } from "../inspector/flow";
import { Metrics } from "../comparison/Charts";
import { useEffect, useRef, useState } from "react";
import {
  Braces,
  Terminal,
  ScrollText,
  ArrowLeftRight,
  EqualNot,
  AlertCircle,
  Check,
  CircleDot,
  ChevronRight,
} from "lucide-react";
import {
  variableText,
  format,
  cellText,
  previousText,
  type State,
  type Variable,
} from "../playback/types";
import { detail, labels } from "../playback/describe";
import { useSession } from "../store";

export function Variables({
  trace,
  vars,
  step,
  calls,
}: {
  trace: (target: Target) => void;
  vars: Variable[];
  step: number;
  calls: State["calls"];
}) {
  const seek = useSession((s) => s.seek);
  const stack = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (stack.current) stack.current.scrollLeft = stack.current.scrollWidth;
  }, [calls.length]);
  const [expand, set] = useState("");
  return (
    <section className="variables">
      <div className="panelhead">
        <Braces size={16} />
        変数<span className="count">{vars.length}</span>
        <span className="spacer" />
        <div className="frame-path" ref={stack} aria-label="コールスタック">
          <code className="muted">main()</code>
          {calls.map(({ entry }) => (
            <button
              key={entry.id}
              onClick={() => seek(entry.step)}
              title={detail(entry) + "　呼び出しへ移動"}
            >
              ›{" "}
              <code>
                {entry.function}(
                {entry.args
                  .map(([, v]) =>
                    Array.isArray(v) ? v.length + "件" : format(v),
                  )
                  .join(", ")}
                )
              </code>
            </button>
          ))}
        </div>
      </div>
      <div className="scroll">
        <table>
          <thead>
            <tr>
              {["変数名", "型", "現在値", "直前の値"].map((t) => (
                <th key={t}>{t}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {vars.map((v) => {
              const a = Array.isArray(v.value);
              const key = v.scope + ":" + v.name;
              const previous = previousText(v);
              return (
                <tr key={key} className={v.changed === step ? "changed" : ""}>
                  <td title={"スコープ " + v.scope}>
                    {a ? (
                      <button
                        className="plain"
                        onClick={() => set(expand === key ? "" : key)}
                      >
                        <ChevronRight
                          size={14}
                          className={expand === key ? "down" : ""}
                        />
                        {v.name}
                      </button>
                    ) : (
                      v.name
                    )}
                  </td>
                  <td>
                    <button
                      className="var-log"
                      title={v.name + " の更新履歴"}
                      onClick={() =>
                        useSession
                          .getState()
                          .inspectHistory({ scope: v.scope, name: v.name })
                      }
                    >
                      <HistoryIcon size={12} />
                      {v.type}
                    </button>
                  </td>
                  <td title={variableText(v)}>
                    <button
                      className="trace-value"
                      title={v.name + " の入力元を追跡"}
                      onClick={() => trace(v)}
                    >
                      {variableText(v)}
                    </button>
                    {expand === key && Array.isArray(v.value) && (
                      <div className="expanded">
                        {v.value.map((n, i) => (
                          <button
                            className="trace-value"
                            key={i}
                            onClick={() => trace({ ...v, index: i })}
                            title="この要素を追跡"
                          >
                            [
                            {v.cols
                              ? Math.floor(i / v.cols) + "][" + (i % v.cols)
                              : i}
                            ]　{cellText(v.type, n)}
                          </button>
                        ))}
                      </div>
                    )}
                  </td>
                  <td title={previous}>
                    {v.previous === undefined ? "—" : previous}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
        {!vars.length && <p className="muted">変数はまだありません</p>}
      </div>
    </section>
  );
}
export function Console({ state }: { state: State }) {
  const {
    history,
    step,
    error,
    seek,
    busy,
    selection,
    source,
    inputs,
    sample,
    pauseForInput,
  } = useSession();
  const [large, openLarge] = useState(false);
  const advice = error && diagnosis(error.message);
  const [log, show] = useState<
    "console" | "events" | "metrics" | "changes" | "complexity"
  >("console");
  useEffect(() => {
    if (selection) show("changes");
    else show((old) => (old === "changes" ? "console" : old));
  }, [selection]);
  const area = useRef<HTMLDivElement>(null);
  const events = history.events;
  const current = events[step - 1];
  useEffect(() => {
    if (area.current) area.current.scrollTop = area.current.scrollHeight;
  }, [step, log, state.outputs.length]);
  useEffect(() => {
    if (error) show("console");
  }, [error]);
  return (
    <section className="console">
      {large && (
        <Scale
          light
          source={source}
          stdin={inputs[sample]}
          close={() => openLarge(false)}
        />
      )}
      <div className="tabs">
        <button
          className={log === "console" ? "tab active" : "tab"}
          onClick={() => show("console")}
        >
          <Terminal size={16} />
          コンソール
        </button>
        <button
          className={log === "events" ? "tab active" : "tab"}
          onClick={() => show("events")}
        >
          <ScrollText size={15} />
          実行ログ
        </button>
        <button
          className={log === "metrics" ? "tab active" : "tab"}
          onClick={() => show("metrics")}
        >
          計測グラフ
        </button>
        <button
          className={log === "complexity" ? "tab active" : "tab"}
          onClick={() => show("complexity")}
        >
          計算量
        </button>
        <button
          className={log === "changes" ? "tab active" : "tab"}
          onClick={() => show("changes")}
        >
          <HistoryIcon size={15} />
          更新履歴
        </button>
        <span className="spacer" />
        <span title="配列要素を含む比較">
          <EqualNot size={16} />
          比較 <b>{state.comparisons}</b>
        </span>
        <span>
          <ArrowLeftRight size={15} />
          交換 <b>{state.swaps}</b>
        </span>
      </div>
      {log === "complexity" ? (
        <Complexity />
      ) : log === "changes" ? (
        <Changes state={state} />
      ) : log === "metrics" ? (
        <Metrics />
      ) : (
        <div className="log" ref={area}>
          {error && log === "console" ? (
            <div className="error">
              <AlertCircle size={16} />行 {error.line} 列 {error.column}　
              <span>
                {error.message}
                {advice?.help && (
                  <>
                    <br />
                    {advice.help}
                  </>
                )}
              </span>
              {advice?.large && (
                <button
                  disabled={busy}
                  onClick={() => {
                    pauseForInput();
                    openLarge(true);
                  }}
                >
                  軽量履歴で開く
                </button>
              )}
              {events.length > 0 && (
                <button onClick={() => seek(events.length)}>
                  エラー直前へ ・ {events.length} ステップ
                </button>
              )}
            </div>
          ) : log === "events" ? (
            events.slice(Math.max(0, step - 150), step).map((e) => (
              <button key={e.step} onClick={() => seek(e.step)}>
                <code>
                  #{e.step}　L{e.line}
                </code>
                {labels[e.kind]}　{detail(e)}
              </button>
            ))
          ) : (
            <>
              <div className="message">
                <CircleDot size={13} />
                {busy
                  ? "コードを解析中…"
                  : events.length
                    ? "実行履歴を記録しました　" + events.length + " ステップ"
                    : "F5 でコードを実行"}
              </div>
              {state.outputs.length > 0 && (
                <pre>
                  {state.outputs
                    .map((i) => {
                      const e = events[i];
                      return e.kind === "Output"
                        ? e.text + (e.layout === "inline" ? "" : "\n")
                        : "";
                    })
                    .join("")}
                </pre>
              )}
              {current?.kind === "ExecutionFinished" && (
                <div className="success">
                  <Check size={14} />
                  正常に終了しました
                </div>
              )}
            </>
          )}
        </div>
      )}
    </section>
  );
}
