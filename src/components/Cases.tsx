import { useState, useRef, useEffect } from "react";
import { cancel } from "../engine";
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
  function remove() {
    if (!window.confirm("選択中のケースを削除しますか？")) return;
    const next = items.filter((_, i) => i !== index);
    save(next.length ? next : [newCase(1)]);
    show(results.filter((_, i) => i !== index));
    select(Math.max(0, index - 1));
  }
  function stop() {
    if (running) {
      token.current++;
      cancel();
      busy(false);
    }
  }
  function dismiss(replay = false) {
    if (warning && !window.confirm("保存できなかった変更を破棄しますか？"))
      return false;
    stop();
    close(replay);
    return true;
  }
  async function run() {
    const id = ++token.current;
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
                      (running && done === i ? "実行中" : "—"))}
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
            改行コードの違いと末尾の改行 1
            つを無視します。空の期待出力も判定できます。
          </small>
          <div className="case-error" role="alert">
            {warning}
          </div>
        </div>
      </div>
      <div className="case-bottom">
        <div>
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
        <button
          disabled={running || oversized(item)}
          onClick={() => {
            if (dismiss(true)) {
              s.edit(s.source, item.stdin);
              void s.run();
            }
          }}
        >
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
            disabled={items.some(oversized)}
          >
            一括実行
          </button>
        )}
      </div>
    </dialog>
  );
}
