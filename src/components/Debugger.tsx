import { useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowDownToLine,
  ArrowUpFromLine,
  CornerDownRight,
  TextCursorInput,
  Split,
} from "lucide-react";
import { currentLine } from "../editor/CodeEditor";
import { cancel, execute } from "../engine";
import { useSession } from "../store";
import { History } from "../playback/history";
import { stdout } from "../editor/inputLab";
import { variableText } from "../playback/types";
import { labels } from "../playback/describe";
import {
  destination,
  statement,
  editable,
  type StepKind,
} from "../playback/stepping";
import { Compatibility } from "./Compatibility";
import "./debugger.css";

const steps = [
  ["into", "ステップイン", "F11", ArrowDownToLine],
  ["over", "ステップオーバー", "F10", CornerDownRight],
  ["out", "ステップアウト", "Shift+F11", ArrowUpFromLine],
  ["cursor", "カーソル行まで", "Ctrl+F10", TextCursorInput],
] as const;
export function Debugger() {
  const { history, step, busy, mode } = useSession();
  const [message, notify] = useState("");
  const [panel, show] = useState<"change" | "compat">();
  function move(kind: StepKind) {
    const s = useSession.getState();
    if (s.busy || s.comparing) return;
    const line = currentLine();
    const next = destination(s.history.events, s.step, kind, line);
    notify(
      next === undefined
        ? kind === "cursor"
          ? line + " 行目はこの先にありません"
          : "呼び出し元がありません"
        : "",
    );
    if (next !== undefined) {
      useSession.setState({ route: undefined });
      s.seek(next);
    }
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (
        useSession.getState().mode !== "デバッグ" ||
        document.querySelector("dialog[open]") ||
        useSession.getState().comparing ||
        e.altKey
      )
        return;
      if (e.key !== "F10" && e.key !== "F11") return;
      e.preventDefault();
      e.stopPropagation();
      move(
        e.key === "F10"
          ? e.ctrlKey
            ? "cursor"
            : "over"
          : e.shiftKey
            ? "out"
            : "into",
      );
    }
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  }, []);
  useEffect(() => notify(""), [step, history]);
  if (mode !== "デバッグ") return null;
  function open(which: "change" | "compat") {
    useSession.getState().pauseForInput();
    show(which);
  }
  function close() {
    show(undefined);
    const s = useSession.getState();
    if (s.auto && !s.error && !s.history.events.length && s.source.trim())
      void s.run(true);
  }
  return (
    <>
      <div className="debug-actions">
        {steps.map(([kind, label, shortcut, Icon]) => (
          <button
            key={kind}
            title={label + " (" + shortcut + ")"}
            aria-label={label}
            disabled={busy || step >= history.events.length}
            onClick={() => move(kind)}
          >
            <Icon size={14} />
            <span>{label.replace("ステップ", "")}</span>
          </button>
        ))}
        <button
          title="値を変更して再実行"
          disabled={
            busy || !history.events.some((e) => e.kind === "LineExecuted")
          }
          onClick={() => open("change")}
        >
          <Split size={14} />
          値変更
        </button>
        <button disabled={busy} onClick={() => open("compat")}>
          互換性
        </button>
      </div>
      {message && (
        <div className="debug-notice" role="status">
          {message}
        </div>
      )}
      {panel === "change" && <Experiment close={close} />}
      {panel === "compat" && <Compatibility close={close} />}
    </>
  );
}

function Experiment({ close }: { close: () => void }) {
  const { history, source, step, inputs, sample, error } = useSession();
  const lines = useMemo(() => source.split("\n"), [source]);
  const starts = useMemo(
    () =>
      history.events
        .filter((e) => e.kind === "LineExecuted")
        .map((e) => e.step),
    [history],
  );
  const [at, pick] = useState(
    statement(history.events, step) ?? starts.at(-1) ?? 0,
  );
  const vars = useMemo(() => editable(history.at(at).vars), [history, at]);
  const [selected, select] = useState(0),
    [index, cell] = useState(0),
    [text, edit] = useState("");
  const [busy, wait] = useState(false),
    [msg, notify] = useState("");
  const [result, set] = useState<{ history: History; error?: string }>(),
    [pos, seek] = useState(0);
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    dialog.current!.showModal();
  }, []);
  const v = vars[selected];
  const old = Array.isArray(v?.value) ? v.value[index] : v?.value;
  const change =
    typeof old === "boolean"
      ? text === "true"
        ? true
        : text === "false"
          ? false
          : undefined
      : v?.type === "f64"
        ? /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(text) &&
          Number.isFinite(Number(text))
          ? text
          : undefined
        : /^-?\d{1,20}$/.test(text)
          ? Number.isSafeInteger(Number(text))
            ? Number(text)
            : text
          : undefined;
  function reset() {
    set(undefined);
    notify("");
    edit("");
  }
  async function run() {
    if (!v || change === undefined) return;
    wait(true);
    set(undefined);
    notify("");
    try {
      const r = await execute(source, inputs[sample], {
        step: at,
        name: v.name,
        scope: v.scope,
        index: Array.isArray(v.value) ? index : undefined,
        value: change,
      });
      const events = "Ok" in r ? r.Ok : (r.Err.history ?? []);
      const write = events[at];
      if (
        !write ||
        !(write.kind === "VariableChanged" || write.kind === "ArrayWrite") ||
        write.name !== v.name
      ) {
        notify("Err" in r ? r.Err.message : "変更位置を確認してください");
        return;
      }
      set({
        history: new History(events),
        error: "Err" in r ? r.Err.line + " 行 " + r.Err.message : undefined,
      });
      seek(events.length);
    } catch (e) {
      notify(String(e));
    } finally {
      wait(false);
    }
  }
  function finish() {
    if (busy) cancel();
    close();
  }
  const event = result?.history.events[pos - 1];
  return (
    <dialog
      ref={dialog}
      className="debug-dialog"
      onCancel={finish}
      aria-label="値を変更して再実行"
    >
      <div className="debug-title">
        <strong>値を変更して再実行</strong>
        <button onClick={finish}>元の実行に戻る</button>
      </div>
      <p>
        指定した文の直前まで同じ入力で実行し、値を一度だけ置き換えます。元のコードと履歴は保持されます。
      </p>
      <div className="debug-line">
        <button
          disabled={busy || at <= starts[0]}
          onClick={() => {
            pick(starts[starts.indexOf(at) - 1]);
            select(0);
            cell(0);
            reset();
          }}
        >
          前の文
        </button>
        <code>
          #{at}　{history.events[at - 1]?.line} 行　
          {lines[(history.events[at - 1]?.line ?? 1) - 1]?.trim()}
        </code>
        <button
          disabled={busy || at >= starts.at(-1)!}
          onClick={() => {
            pick(starts[starts.indexOf(at) + 1]);
            select(0);
            cell(0);
            reset();
          }}
        >
          次の文
        </button>
      </div>
      {v ? (
        <div className="debug-line">
          <select
            aria-label="変更する変数"
            disabled={busy}
            value={selected}
            onChange={(e) => {
              select(Number(e.target.value));
              cell(0);
              reset();
            }}
          >
            {vars.map((x, i) => (
              <option key={i} value={i}>
                {x.name} ・ {x.type}
              </option>
            ))}
          </select>
          {Array.isArray(v.value) && (
            <select
              aria-label="添字"
              value={index}
              disabled={busy}
              onChange={(e) => {
                cell(Number(e.target.value));
                reset();
              }}
            >
              {v.value.map((_, i) => (
                <option key={i} value={i}>
                  [{i}]
                </option>
              ))}
            </select>
          )}
          <code>{String(old)} → </code>
          <input
            aria-label="変更後の値"
            disabled={busy}
            placeholder={
              typeof old === "boolean"
                ? "true / false"
                : v.type === "f64"
                  ? "小数"
                  : "整数"
            }
            value={text}
            onChange={(e) => {
              reset();
              edit(e.target.value.trim());
            }}
          />
          <button
            className="primary"
            disabled={busy || change === undefined || change === old}
            onClick={run}
          >
            変更して再実行
          </button>
        </div>
      ) : (
        <p>
          この位置に変更可能な整数・bool・整数配列がありません。別の文を選んでください。
        </p>
      )}
      {msg && <p role="alert">{msg}</p>}
      {result && (
        <>
          <div className="output-pair">
            {[history, result.history].map((h, i) => (
              <div key={i}>
                <b>
                  {i ? "変更後" : "元の実行"}　{h.events.length} ステップ
                </b>
                <pre>{stdout(h.events) || "（出力なし）"}</pre>
                <span>{i ? result.error : error?.message}</span>
              </div>
            ))}
          </div>
          <strong>変更後の履歴</strong>
          <div className="debug-line">
            <button onClick={() => seek(at + 1)}>変更位置</button>
            <input
              type="range"
              aria-label="変更後の履歴"
              min={at + 1}
              max={result.history.events.length}
              value={pos}
              onChange={(e) => seek(Number(e.target.value))}
            />
            <span>
              #{pos}　{event?.line} 行　{event && labels[event.kind]}
            </span>
          </div>
          <pre>
            {event && lines[event.line - 1]}
            {"\n"}
            {result.history
              .at(pos)
              .vars.map((x) => x.name + " = " + variableText(x))
              .join("\n")}
          </pre>
        </>
      )}
    </dialog>
  );
}
