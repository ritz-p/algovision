import { useEffect, useRef, useState } from "react";
import { cancel, execute } from "../engine";
import {
  differences,
  scan,
  summary,
  type Report,
} from "../editor/compatibility";

const key = "algovision.compat.v1";
type Series = {
  name: string;
  last: Report;
  history: { date: string; total: number; completed: number }[];
};
function read(): Series[] {
  try {
    const all = JSON.parse(localStorage.getItem(key) ?? "[]");
    return Array.isArray(all)
      ? all.filter(
          (x) => Array.isArray(x?.last?.rows) && Array.isArray(x.history),
        )
      : [];
  } catch {
    return [];
  }
}
export function Compatibility({ close }: { close: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null),
    input = useRef<HTMLInputElement>(null);
  const [series, store] = useState(read);
  const [name, choose] = useState(series[0]?.name ?? "");
  const current = series.find((s) => s.name === name);
  const [msg, notify] = useState(""),
    [filter, query] = useState(""),
    [running, busy] = useState(false);
  const token = useRef(0);
  useEffect(() => {
    dialog.current!.showModal();
    input.current!.setAttribute("webkitdirectory", "");
    return () => {
      token.current++;
    };
  }, []);
  function stop() {
    token.current++;
    if (running) cancel();
    busy(false);
    notify("中止しました。前回の結果は保持されます。");
  }
  async function measure(files: File[]) {
    if (!files.length) return;
    const label = name.trim() || files[0].webkitRelativePath.split("/")[0];
    const id = ++token.current;
    busy(true);
    try {
      const report = await scan(
        files.map((f) => ({
          path: f.webkitRelativePath || f.name,
          size: f.size,
          read: async () =>
            new TextDecoder("utf-8", { fatal: true }).decode(
              await f.arrayBuffer(),
            ),
        })),
        execute,
        (n, total) => notify(n + " / " + total + " 件"),
        () => id === token.current,
      );
      if (id !== token.current) return;
      const old = series.find((x) => x.name === label);
      const { total, completed } = summary(report.rows);
      report.rows = differences(report, old?.last);
      const next = [
        {
          name: label,
          last: report,
          history: [
            ...(old?.history ?? []),
            { date: report.date, total, completed },
          ].slice(-20),
        },
        ...series.filter((x) => x !== old),
      ];
      store(next);
      choose(label);
      query("");
      notify("測定が完了しました");
      try {
        localStorage.setItem(key, JSON.stringify(next));
      } catch {
        notify("保存容量を超えました。結果を JSON で保存してください");
      }
    } catch (e) {
      if (id === token.current) notify(String(e));
    } finally {
      if (id === token.current) busy(false);
    }
  }
  const rows = current?.last.rows ?? [],
    stats = summary(rows);
  const changed = rows.filter((r) => r.previous && r.status !== r.previous);
  const visible =
    filter === "前回と差"
      ? changed
      : rows.filter((r) => !filter || r.status === filter);
  const reasons = new Map<string, number>();
  for (const r of rows)
    if (r.reason) reasons.set(r.reason, (reasons.get(r.reason) ?? 0) + 1);
  function download() {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify(current, null, 2)], {
        type: "application/json",
      }),
    );
    a.download = "compatibility.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 3000);
  }
  return (
    <dialog
      className="debug-dialog"
      aria-label="Rust 互換性"
      ref={dialog}
      onCancel={() => {
        stop();
        close();
      }}
    >
      <div className="debug-title">
        <strong>Rust 互換性</strong>
        <button
          onClick={() => {
            stop();
            close();
          }}
        >
          閉じる
        </button>
      </div>
      <p>
        フォルダー内の .rs を端末の実行器で検査します。隣の同名 .in と .out
        があれば入力と期待出力に使います。外部への送信はありません。
      </p>
      <div className="debug-line">
        <input
          aria-label="測定名"
          placeholder="測定名（省略時はフォルダー名）"
          value={name}
          disabled={running}
          list="compat-series"
          maxLength={80}
          onChange={(e) => {
            choose(e.target.value);
            query("");
          }}
        />
        <datalist id="compat-series">
          {series.map((x) => (
            <option key={x.name}>{x.name}</option>
          ))}
        </datalist>
        <input
          type="file"
          multiple
          ref={input}
          aria-label="測定フォルダー"
          hidden
          onChange={(e) => {
            const files = Array.from(e.target.files ?? []);
            e.target.value = "";
            void measure(files);
          }}
        />
        {running ? (
          <button onClick={stop}>中止</button>
        ) : (
          <button className="primary" onClick={() => input.current?.click()}>
            フォルダーを選んで測定
          </button>
        )}
        <span role="status">{msg}</span>
      </div>
      {current && (
        <>
          <div className="debug-line">
            <b>
              完走 {stats.completed} / {stats.total}　{stats.rate}　入力付き{" "}
              {stats.inputCompleted} / {stats.withInput}
            </b>
            <button onClick={download}>JSON 保存</button>
            <button
              disabled={running}
              onClick={() => {
                if (confirm("この測定履歴を削除しますか？")) {
                  const rest = series.filter((x) => x !== current);
                  localStorage.setItem(key, JSON.stringify(rest));
                  store(rest);
                  choose(rest[0]?.name ?? "");
                  query("");
                }
              }}
            >
              履歴を削除
            </button>
          </div>
          <small>
            空のひな形を除外。出力差があっても完走に含めます。前回との比較はコードと入出力が同じファイルのみです。
          </small>
          <div className="compat-trend">
            {current.history.map((x) => (
              <span key={x.date}>
                {new Date(x.date).toLocaleString("ja-JP")}　{x.completed}/
                {x.total}
              </span>
            ))}
          </div>
          {!!reasons.size && (
            <details>
              <summary>未対応の内訳</summary>
              {[...reasons]
                .sort((a, b) => b[1] - a[1])
                .map(([k, n]) => (
                  <p key={k}>
                    {k}　{n} 件
                  </p>
                ))}
            </details>
          )}
          <div className="compat-filter">
            {[
              ["", rows.length],
              ["前回と差", changed.length],
              ...stats.groups,
            ].map(([k, n]) => (
              <button
                key={k}
                aria-pressed={filter === k}
                onClick={() => query(String(k))}
              >
                {k || "全件"} {n}
              </button>
            ))}
          </div>
          <div className="compat-results">
            {visible.map((r) => (
              <div key={r.file}>
                <code>
                  {r.file}
                  {r.line ? "　" + r.line + " 行" : ""}
                </code>
                <span>
                  {r.previous && r.previous !== r.status
                    ? r.previous + " → "
                    : ""}
                  {r.status}
                </span>
                <small>{r.reason}</small>
              </div>
            ))}
          </div>
        </>
      )}
    </dialog>
  );
}
