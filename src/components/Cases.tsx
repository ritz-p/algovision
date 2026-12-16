import { useState, useRef, useEffect } from "react";
import { cancel } from "../engine";
import { shrink } from "../editor/shrink";
import { CaseTools } from "./CaseTools";
import {
  benchmark,
  type Measurement,
  type Format,
} from "../editor/experiments";
import type { CompareOptions } from "../editor/inputLab";
import { samples } from "../samples";
import { useSession } from "../store";
import {
  type TestCase,
  type Result,
  newCase,
  loadCases,
  runCases,
  byteLength,
  maxBytes,
} from "../editor/inputLab";
import "./cases.css";

export function Cases({ close }: { close: (replay?: boolean) => void }) {
  const s = useSession();
  const stdin = s.inputs[s.sample];
  const key = "algovision.cases.v1." + samples[s.sample].file;
  const [items, setItems] = useState(() => loadCases(key, stdin));
  const [index, select] = useState(0);
  const [results, show] = useState<(Result | undefined)[]>([]);
  const [running, busy] = useState(false);
  const [warning, warn] = useState("");
  const [mode, setMode] = useState<CompareOptions["mode"]>("exact"),
    [epsilon, setEpsilon] = useState("0.000001");
  const [tools, configure] = useState(false),
    [points, plot] = useState<Measurement[]>([]);
  const [reference, setReference] = useState(false);
  const [refWarning, refWarn] = useState("");
  const [code, setCode] = useState(() => {
    try {
      return localStorage.getItem(key + ".reference") ?? "";
    } catch {
      return "";
    }
  });
  const [fast, speed] = useState(false);
  const [message, notify] = useState("");
  const [task, setTask] = useState<"cases" | "bench" | "shrink">("cases");
  const invalid =
    mode === "numeric" &&
    (!epsilon.trim() || !Number.isFinite(+epsilon) || +epsilon < 0);
  const token = useRef(0),
    dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = dialog.current!;
    d.showModal();
    return () => {
      token.current++;
      d.close();
    };
  }, []);
  const item = items[index],
    answer = results[index];
  const oversized = (c: TestCase) =>
    byteLength(c.stdin) > maxBytes || byteLength(c.expected) > maxBytes;
  function save(next: TestCase[]) {
    setItems(next);
    try {
      if (next.some(oversized))
        throw Error(
          "標準入力と期待出力は各 32 KiB 以内です。未保存の変更があります。",
        );
      localStorage.setItem(key, JSON.stringify(next));
      warn("");
    } catch (e) {
      warn("保存できませんでした　" + String(e));
    }
  }
  function change(patch: Partial<TestCase>) {
    save(items.map((c, i) => (i === index ? { ...c, ...patch } : c)));
    if (patch.name === undefined)
      show(results.map((r, i) => (i === index ? undefined : r)));
  }
  function add() {
    save([...items, newCase(items.length + 1)]);
    select(items.length);
  }
  async function measure(kind: Format, n: number, seed: number, base: number) {
    const id = ++token.current;
    busy(true);
    setTask("bench");
    plot([]);
    await benchmark(
      s.source,
      kind,
      n,
      seed,
      base,
      () => id === token.current,
      (p) => plot((old) => [...old, p]),
    );
    if (id === token.current) busy(false);
  }
  function replay(step?: number) {
    if (dismiss(true)) {
      s.edit(s.source, item.stdin);
      void s.run(false, step);
    }
  }
  function remove() {
    if (!window.confirm("選択中のケースを削除しますか？")) return;
    const next = items.filter((_, i) => i !== index);
    save(next.length ? next : [newCase(1)]);
    show(results.filter((_, i) => i !== index));
    select(Math.max(0, index - 1));
  }
  function stop() {
    if (running) {
      if (task === "shrink") notify("縮小を中断しました");
      token.current++;
      cancel();
      busy(false);
    }
  }
  function dismiss(replay = false) {
    if (
      (warning || refWarning) &&
      !window.confirm("保存できなかった変更を破棄しますか？")
    )
      return false;
    stop();
    close(replay);
    return true;
  }
  async function reduceWA() {
    const id = ++token.current;
    setTask("shrink");
    busy(true);
    try {
      const found = await shrink(
        s.source,
        item,
        { mode, tolerance: +epsilon, reference: code, fast },
        () => id === token.current,
        (n) => notify("縮小中　" + n + " / 64"),
      );
      if (id !== token.current) return;
      if (!found) {
        notify("不一致を保つ小さな候補は見つかりませんでした");
        return;
      }
      save([...items, found.item]);
      show((old) => {
        const a = old.slice();
        a[items.length] = found.answer;
        return a;
      });
      select(items.length);
      notify(
        "縮小ケースを追加しました　" +
          byteLength(item.stdin) +
          " → " +
          byteLength(found.item.stdin) +
          " B",
      );
    } finally {
      if (id === token.current) busy(false);
    }
  }
  async function run() {
    notify("");
    const id = ++token.current;
    setTask("cases");
    show([]);
    busy(true);
    await runCases(
      s.source,
      items,
      () => id === token.current,
      (i, r) =>
        show((old) => {
          const a = old.slice();
          a[i] = r;
          return a;
        }),
      undefined,
      {
        mode,
        fast,
        tolerance: +epsilon,
        reference: reference ? code : undefined,
      },
    );
    if (id === token.current) busy(false);
  }
  const done = results.filter(Boolean).length;
  return (
    <dialog
      ref={dialog}
      className="cases"
      aria-label="テストケース"
      onCancel={(e) => {
        e.preventDefault();
        dismiss();
      }}
    >
      <div className="case-top">
        <strong>テストケース</strong>
        <span>{samples[s.sample].name}</span>
        <button aria-label="テストケースを閉じる" onClick={() => dismiss()}>
          閉じる ×
        </button>
      </div>
      <div className="judge-bar">
        <select
          aria-label="比較方法"
          disabled={running}
          value={mode}
          onChange={(e) => {
            setMode(e.target.value as CompareOptions["mode"]);
            show([]);
          }}
        >
          <option value="exact">厳密比較</option>
          <option value="words">空白差を無視</option>
          <option value="numeric">数値の誤差を許容</option>
        </select>
        {mode === "numeric" && (
          <label>
            絶対誤差{" "}
            <input
              type="number"
              min="0"
              step="any"
              value={epsilon}
              aria-invalid={invalid}
              disabled={running}
              onChange={(e) => {
                setEpsilon(e.target.value);
                show([]);
              }}
            />
          </label>
        )}
        <label>
          <input
            type="checkbox"
            disabled={running}
            checked={reference}
            onChange={(e) => {
              setReference(e.target.checked);
              show([]);
            }}
          />{" "}
          愚直解と比較
        </label>
        <label>
          <input
            type="checkbox"
            checked={fast}
            disabled={running}
            onChange={(e) => {
              speed(e.target.checked);
              show([]);
            }}
          />{" "}
          高速判定（出力のみ）
        </label>
        <button
          aria-expanded={tools}
          disabled={running}
          onClick={() => configure(!tools)}
        >
          入力生成・計測 {tools ? "▴" : "▾"}
        </button>
      </div>
      <div hidden={!tools}>
        <CaseTools
          remaining={32 - items.length}
          running={running}
          points={points}
          measure={measure}
          add={(a) => {
            save([...items, ...a]);
            select(items.length);
            configure(false);
          }}
        />
      </div>
      {reference && (
        <div className="ref-code">
          <label>
            参照解（Rust）
            <textarea
              aria-label="参照解"
              disabled={running}
              spellCheck={false}
              placeholder="同じ標準入力で実行する Rust コード"
              value={code}
              onChange={(e) => {
                setCode(e.target.value);
                show([]);
                try {
                  localStorage.setItem(key + ".reference", e.target.value);
                  refWarn("");
                } catch {
                  refWarn("参照解を保存できませんでした");
                }
              }}
            />
          </label>
          <small>端末に自動保存 ・ 登録した期待出力は変更しません。</small>
        </div>
      )}
      <div className="case-body">
        <aside>
          <div className="case-list">
            {items.map((c, i) => (
              <button
                key={i}
                aria-pressed={i === index}
                onClick={() => select(i)}
              >
                <span>{c.name || "ケース " + (i + 1)}</span>
                <b data-status={results[i]?.status}>
                  {oversized(c)
                    ? "超過"
                    : (results[i]?.status ??
                      (running && task === "cases" && done === i
                        ? "実行中"
                        : "—"))}
                </b>
              </button>
            ))}
          </div>
          <button disabled={running || items.length >= 32} onClick={add}>
            ＋ ケース追加
          </button>
        </aside>
        <div className="case-detail">
          <div className="case-row">
            <input
              aria-label="ケース名"
              maxLength={60}
              disabled={running}
              value={item.name}
              onChange={(e) => change({ name: e.target.value })}
            />
            <button disabled={running} onClick={() => change({ stdin })}>
              編集中の入力をコピー
            </button>
            <button disabled={running} onClick={remove}>
              削除
            </button>
          </div>
          <div className="case-columns">
            <label>
              標準入力
              <textarea
                aria-label="ケースの標準入力"
                disabled={running}
                spellCheck={false}
                value={item.stdin}
                onChange={(e) => change({ stdin: e.target.value })}
              />
            </label>
            {reference ? (
              <label>
                参照解の出力
                <textarea readOnly value={answer?.reference ?? ""} />
              </label>
            ) : (
              <label>
                <span>
                  期待出力　
                  <input
                    type="checkbox"
                    aria-label="出力を判定"
                    disabled={running}
                    checked={item.judge}
                    onChange={(e) => change({ judge: e.target.checked })}
                  />{" "}
                  判定する
                </span>
                <textarea
                  aria-label="期待出力"
                  disabled={running}
                  spellCheck={false}
                  placeholder="入力すると判定が有効になります"
                  value={item.expected}
                  onChange={(e) =>
                    change({ expected: e.target.value, judge: true })
                  }
                />
              </label>
            )}
          </div>
          <div className="case-row">
            実際の出力 <b data-status={answer?.status}>{answer?.status}</b>
            <span className="case-error">{answer?.detail}</span>
          </div>
          <pre>
            {answer
              ? answer.actual || "（出力なし）"
              : "一括実行するとここに結果を表示します"}
          </pre>
          <small>
            {mode === "exact"
              ? "改行コードの違いと末尾の改行 1 つを無視します。"
              : mode === "words"
                ? "空白と改行で区切った単語を比較します。"
                : "空白で区切った数値の絶対誤差を比較します。数値以外は単語単位で比較します。"}
          </small>
          <div className="case-error" role="alert">
            {warning} {refWarning}{" "}
            {reference && byteLength(code) > maxBytes
              ? "参照解は32 KiB以内です。"
              : ""}
          </div>
        </div>
      </div>
      <div className="case-bottom">
        <div>
          {message && <small aria-live="polite">{message}</small>}
          <strong aria-live="polite">
            {done} / {items.length} 件{"　"}
            {["AC", "WA", "RE", "未判定"]
              .map(
                (k) => k + " " + results.filter((r) => r?.status === k).length,
              )
              .join("　")}
          </strong>
          <small>
            編集したケースはこの端末に教材別に自動保存します（最大 32 件）。
          </small>
        </div>
        {reference && answer?.status === "WA" && (
          <button
            disabled={running || items.length >= 32 || invalid}
            onClick={reduceWA}
            title="最大64回試し、両方の実行に成功して不一致になる入力を別ケースに追加します"
          >
            反例を縮小
          </button>
        )}
        {answer?.status === "WA" && answer.step !== undefined && (
          <button
            disabled={running || oversized(item)}
            onClick={() => replay(answer.step)}
          >
            {answer.missing ? "出力不足・末尾へ" : "不一致の出力へ"} #
            {answer.step}
          </button>
        )}
        <button disabled={running || oversized(item)} onClick={() => replay()}>
          この入力で再生
        </button>
        {running ? (
          <button className="case-run" onClick={stop}>
            一括停止
          </button>
        ) : (
          <button
            className="case-run"
            onClick={run}
            disabled={
              items.some(oversized) ||
              invalid ||
              (reference && (!code.trim() || byteLength(code) > maxBytes))
            }
          >
            一括実行
          </button>
        )}
      </div>
    </dialog>
  );
}
