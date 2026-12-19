import { parseCell } from "../playback/dataPoint";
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
import { keyOf } from "../editor/workspace";
import { detail, labels } from "../playback/describe";
import {
  destination,
  statement,
  editable,
  isMap,
  cellLabel,
  firstDifference,
  comparisonReady,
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
  const { history, step, busy, mode, cell, dataHits, resumed } = useSession();
  const [message, notify] = useState("");
  const [panel, show] = useState<"change" | "compat" | "data">();
  function move(kind: StepKind) {
    const s = useSession.getState();
    if (s.busy || s.comparing) return;
    const line = currentLine();
    const next = destination(s.history.events, s.step, kind, line);
    notify(
      next === undefined
        ? kind === "cursor"
          ? line + " 行目はこの先にありません"
          : kind === "out"
            ? "呼び出し元がありません"
            : "前の該当箇所がありません"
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
        (e.altKey && e.key !== "F10" && e.key !== "F11")
      )
        return;
      if (e.key !== "F10" && e.key !== "F11") return;
      e.preventDefault();
      e.stopPropagation();
      move(
        e.altKey
          ? e.key === "F10"
            ? "backOver"
            : "backOut"
          : e.key === "F10"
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
  function open(which: "change" | "compat" | "data") {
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
        {(
          [
            ["backOver", "逆オーバー", "Alt+F10"],
            ["backOut", "逆アウト", "Alt+F11"],
            ["previousTrue", "前の条件成立", ""],
          ] as const
        ).map(([kind, label, key]) => (
          <button
            key={kind}
            title={label + " " + key}
            disabled={busy || !step}
            onClick={() => move(kind)}
          >
            {label}
          </button>
        ))}
        <button
          disabled={busy}
          title="データブレークポイント"
          aria-label="データブレークポイント"
          onClick={() => open("data")}
        >
          {cell ? cellName(cell) + " · " + dataHits.length : "要素で停止"}
        </button>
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
      <CompareRun />
      {resumed !== undefined && step === resumed && step > 0 && (
        <div className="debug-notice" role="status">
          編集前の位置に近い {history.events[step - 1]?.line}{" "}
          行目で停止しました。{" "}
          <button onClick={() => useSession.getState().seek(0)}>先頭へ</button>
        </div>
      )}
      {panel === "data" && <DataDialog close={close} />}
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

function CompareRun() {
  const s = useSession();
  const { history, source, error, busy, sample, inputs } = s;
  const key = keyOf(s, sample),
    input = inputs[sample];
  const [base, pin] = useState<{
    history: History;
    source: string;
    key: string;
    input: string;
    error?: string;
  }>();
  const ready = base && key === base.key && base.input === input;
  const completed = comparisonReady(history.events.length, error?.message);
  const diff = useMemo(
    () =>
      ready && base.history !== history && completed
        ? firstDifference(base.history.events, history.events)
        : undefined,
    [ready, base, history, completed],
  );
  const changed =
    diff ??
    (base?.error !== error?.message ? history.events.length : undefined);
  const describe = (h: History, code: string, err?: string) => {
    const e = h.events[changed ?? -1];
    return e
      ? e.line +
          " 行 " +
          code.split("\n")[e.line - 1]?.trim() +
          "　" +
          (detail(e) || labels[e.kind])
      : (err ?? "終了");
  };
  return (
    <div className="debug-actions">
      <button
        disabled={busy || !history.events.length}
        onClick={() =>
          pin({ history, source, input, key, error: error?.message })
        }
      >
        {base ? "基準を更新" : "比較用に実行履歴を保持"}
      </button>
      {base && (
        <>
          <button onClick={() => pin(undefined)}>解除</button>
          {!ready ? (
            "同じタブ・入力で比較できます"
          ) : history === base.history || !completed ? (
            "編集して再実行すると比較できます"
          ) : changed === undefined ? (
            "処理と値は同じです"
          ) : (
            <>
              <button
                disabled={busy || s.comparing || !history.events.length}
                onClick={() => {
                  useSession.setState({ route: undefined });
                  s.seek(Math.min(history.events.length, changed + 1));
                }}
              >
                最初の差 #{changed + 1}
              </button>
              <code>
                前 {describe(base.history, base.source, base.error)} → 今{" "}
                {describe(history, source, error?.message)}
              </code>
            </>
          )}
        </>
      )}
    </div>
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
  const slot = v && isMap(v) ? index * 2 + 1 : index;
  const raw = Array.isArray(v?.value) ? v.value[slot] : v?.value;
  const char = v?.type.includes("char") || v?.type === "Vec<String>";
  const string = v?.type === "String" || char;
  const old =
    Array.isArray(v?.value) && typeof raw === "number"
      ? char
        ? String.fromCodePoint(raw)
        : v.type.includes("bool")
          ? Boolean(raw)
          : raw
      : raw;
  const change = string
    ? char && [...text].length !== 1
      ? undefined
      : text
    : typeof old === "boolean"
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
        index: Array.isArray(v.value) ? slot : undefined,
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
              {v.value
                .slice(0, isMap(v) ? v.value.length / 2 : v.value.length)
                .map((_, i) => (
                  <option key={i} value={i}>
                    {cellLabel(v, isMap(v) ? i * 2 + 1 : i)}
                  </option>
                ))}
            </select>
          )}
          <code>{String(old)} → </code>
          <input
            aria-label="変更後の値"
            disabled={busy}
            placeholder={
              string
                ? char
                  ? "1文字"
                  : "文字列（引用符なし）"
                : typeof old === "boolean"
                  ? "true / false"
                  : v.type === "f64"
                    ? "小数"
                    : "整数"
            }
            value={text}
            onChange={(e) => {
              reset();
              edit(string ? e.target.value : e.target.value.trim());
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
        <p>この位置に変更可能な変数がありません。別の文を選んでください。</p>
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

function cellName(c: NonNullable<ReturnType<typeof parseCell>>) {
  return (
    c.name +
    "[" +
    c.row +
    "]" +
    (c.column === undefined ? "" : "[" + c.column + "]")
  );
}
function DataDialog({ close }: { close: () => void }) {
  const { history, step, cell, dataHits, monitor, seek } = useSession();
  const dialog = useRef<HTMLDialogElement>(null);
  const [value, set] = useState(cell ? cellName(cell) : "");
  const point = parseCell(value);
  const vars = history
    .at(step)
    .vars.filter((v) => Array.isArray(v.value) && !v.movedTo && !isMap(v));
  useEffect(() => {
    const el = dialog.current!;
    el.showModal();
    return () => el.close();
  }, []);
  return (
    <dialog
      className="debug-dialog"
      ref={dialog}
      onCancel={close}
      aria-label="データブレークポイント"
    >
      <div className="debug-title">
        <strong>配列の要素で停止</strong>
        <button onClick={close}>閉じる</button>
      </div>
      <p>
        指定した位置の値が変わったとき、追加・削除されたときに停止します。逆再生でも有効です。別のファイルを開くと解除されます。
      </p>
      <form
        className="debug-line"
        onSubmit={(e) => {
          e.preventDefault();
          if (point) {
            monitor(point);
            close();
          }
        }}
      >
        <input
          autoFocus
          aria-label="監視する要素"
          list="data-cells"
          value={value}
          onChange={(e) => set(e.target.value)}
          placeholder="a[2] または grid[1][0]"
        />
        <datalist id="data-cells">
          {vars.map((v) => (
            <option
              key={v.scope + v.name}
              value={v.name + (v.cols || v.rowOffsets ? "[0][0]" : "[0]")}
            />
          ))}
        </datalist>
        <button disabled={!point}>設定</button>
        <button
          type="button"
          disabled={!cell}
          onClick={() => {
            monitor();
            close();
          }}
        >
          解除
        </button>
      </form>
      {value && !point && (
        <p role="alert">
          変数名と数字の添字を 1 個または 2 個指定してください。
        </p>
      )}
      {cell && (
        <>
          <p>
            {cellName(cell)} の変化　{dataHits.length} 件
          </p>
          <div className="cond-hits">
            {dataHits.slice(0, 200).map((n) => (
              <button
                key={n}
                onClick={() => {
                  seek(n);
                  close();
                }}
              >
                #{n} · {history.events[n - 1].line} 行
              </button>
            ))}
          </div>
        </>
      )}
    </dialog>
  );
}
