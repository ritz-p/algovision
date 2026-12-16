import { useEffect, useMemo, useRef, useState } from "react";
import { cancel } from "../engine";
import { byteLength, compareOutput, newCase } from "../editor/inputLab";
import {
  defaults,
  guess,
  nativeOutput,
  profile,
  windowed,
  type Report,
  type Snapshot,
} from "../editor/scale";
import "./scale.css";

function ArrayView({ a }: { a: Snapshot }) {
  const [row, start] = useState(0),
    [col, left] = useState(0),
    [mode, setMode] = useState("");
  const width = a.cols || 12,
    height = Math.ceil(a.data.length / width);
  const kind = useMemo(() => guess(a), [a]);
  const view = mode || kind;
  const rows = windowed(a, row, col);
  const maxRow = Math.max(0, (a.cols ? height : a.data.length) - 1);
  const page = a.cols ? 10 : 120;
  function move(n: number) {
    start(Math.max(0, Math.min(n, maxRow)));
  }
  return (
    <>
      <div className="scale-row">
        <strong>{a.name}</strong>
        <span>
          {a.cols
            ? height + " × " + width
            : a.data.length.toLocaleString() + " 要素"}
        </span>
        {a.cols > 0 && (
          <select
            aria-label="行列の用途"
            value={mode}
            onChange={(e) => setMode(e.target.value)}
          >
            <option value="">推定 · {kind}</option>
            {["行列", "グリッド", "隣接行列", "DP 表"].map((x) => (
              <option key={x}>{x}</option>
            ))}
          </select>
        )}
        <label>
          {a.cols ? "先頭行" : "先頭位置"}{" "}
          <input
            type="number"
            min={0}
            max={maxRow}
            value={row}
            onChange={(e) => move(Math.floor(+e.target.value))}
          />
        </label>
        {width > 12 && (
          <label>
            先頭列{" "}
            <input
              type="number"
              min={0}
              max={width - 1}
              value={col}
              onChange={(e) =>
                left(
                  Math.min(width - 1, Math.max(0, Math.floor(+e.target.value))),
                )
              }
            />
          </label>
        )}
        <button disabled={!row} onClick={() => move(row - page)}>
          前へ
        </button>
        <button disabled={row + page > maxRow} onClick={() => move(row + page)}>
          次へ
        </button>
      </div>
      <div className="scale-scroll">
        <table className="scale-grid" data-kind={view}>
          <thead>
            <tr>
              <th>{a.cols ? "行 / 列" : "添字"}</th>
              {rows[0]?.map(({ index }, i) => (
                <th key={index}>{a.cols ? col + i : "+" + i}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((cells, r) => (
              <tr key={r}>
                <th>{a.cols ? row + r : row + r * width}</th>
                {cells.map(({ index, value }) => {
                  const display =
                    view === "グリッド" &&
                    a.chars &&
                    value >= 0 &&
                    value <= 1114111
                      ? String.fromCodePoint(value)
                      : value;
                  return (
                    <td
                      key={index}
                      title={
                        a.name +
                        (a.cols
                          ? "[" +
                            Math.floor(index / width) +
                            "][" +
                            (index % width) +
                            "]"
                          : "[" + index + "]") +
                        " = " +
                        value
                      }
                      data-on={value !== 0}
                      data-wall={display === "#"}
                    >
                      {display}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}
function Details({ report }: { report: Report }) {
  const [pos, seek] = useState(0),
    [id, pick] = useState(0);
  const { arrays, changes } = report;
  const change = changes[pos];
  return (
    <>
      <div className="scale-row">
        <strong>変更履歴</strong> {changes.length.toLocaleString()} 件保存 ／
        一致 {report.matched.toLocaleString()} 件
        {changes.length === 10000 && "（保存上限）"}
      </div>
      {change && (
        <>
          <div className="scale-row">
            <button disabled={!pos} onClick={() => seek(pos - 1)}>
              ◀
            </button>
            <input
              aria-label="変更履歴"
              type="range"
              min={0}
              max={changes.length - 1}
              value={pos}
              onChange={(e) => seek(+e.target.value)}
            />
            <button
              disabled={pos === changes.length - 1}
              onClick={() => seek(pos + 1)}
            >
              ▶
            </button>
            <b>#{change[0]}</b> {change[1]} 行　{change[3]}{" "}
            <code>
              {change[2]}
              {change[4] !== null ? "[" + change[4] + "]" : ""}　{change[5]}
            </code>
          </div>
        </>
      )}
      {arrays.length > 0 && (
        <>
          <div className="scale-row">
            <strong>実行終了時の配列</strong>
            <select
              aria-label="表示する配列"
              value={id}
              onChange={(e) => pick(+e.target.value)}
            >
              {arrays.map((a, i) => (
                <option key={i} value={i}>
                  {a.name}
                </option>
              ))}
            </select>
            <small>
              添字は 0 始まり。二次元の書込位置は一次元に換算します。
            </small>
          </div>
          <ArrayView key={id} a={arrays[id]} />
        </>
      )}
      {report.omitted > 0 && (
        <small>保存上限のため {report.omitted} 個の配列を省略しました。</small>
      )}
    </>
  );
}
export function Scale({
  source,
  stdin,
  close,
}: {
  source: string;
  stdin: string;
  close: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null),
    task = useRef<AbortController | undefined>(undefined);
  const [config, set] = useState(defaults),
    [input, edit] = useState(stdin),
    [expected, expect] = useState(""),
    [judge, check] = useState(false);
  const [report, show] = useState<Report>(),
    [error, warn] = useState(""),
    [reference, ref] = useState<string>(),
    [running, busy] = useState("");
  const bytes = useMemo(() => byteLength(input), [input]);
  useEffect(() => {
    const d = dialog.current!;
    d.showModal();
    return () => {
      d.close();
      if (task.current) {
        task.current.abort();
        cancel();
      }
    };
  }, []);
  function reset() {
    show(undefined);
    ref(undefined);
    warn("");
  }
  function stop() {
    task.current?.abort();
    task.current = undefined;
    cancel();
    busy("");
    warn("中断しました");
  }
  async function run(compare = false) {
    reset();
    const controller = new AbortController();
    task.current = controller;
    const signal = controller.signal;
    busy("評価中…");
    try {
      const r = await profile(source, input, config);
      if (signal.aborted) return;
      show(r);
      if (compare) {
        busy("rustc で照合中…");
        const result = await nativeOutput(source, input, signal);
        if (!signal.aborted) ref(result);
      }
    } catch (e) {
      if (!signal.aborted) warn(String(e));
    } finally {
      if (!signal.aborted) {
        busy("");
        task.current = undefined;
      }
    }
  }
  const match = useMemo(
    () =>
      report
        ? compareOutput(report.output, { ...newCase(1), expected, judge })
        : undefined,
    [report, expected, judge],
  );
  const rust = useMemo(
    () =>
      report && reference !== undefined
        ? compareOutput(report.output, {
            ...newCase(1),
            expected: reference,
            judge: true,
          })
        : undefined,
    [report, reference],
  );
  const invalid =
    bytes > 4194304 ||
    ![config.steps, config.timeout, config.interval, config.line].every(
      Number.isSafeInteger,
    ) ||
    config.steps < 1 ||
    config.steps > 5000000 ||
    config.timeout < 1 ||
    config.timeout > 10000 ||
    config.line < 0 ||
    config.interval < 1 ||
    config.interval > 5000000;
  function update(patch: Partial<typeof defaults>) {
    reset();
    set({ ...config, ...patch });
  }
  return (
    <dialog
      className="cases scale"
      aria-label="大規模実行"
      ref={dialog}
      onCancel={close}
    >
      <div className="case-top">
        <strong>大規模実行</strong>
        <span>配列 20 万要素 ・ 標準入力 4 MiB まで</span>
        <button onClick={close}>閉じる ×</button>
      </div>
      <div className="scale-main">
        <fieldset disabled={!!running}>
          <div className="scale-row">
            <button
              aria-pressed={!config.light}
              onClick={() =>
                update({
                  light: false,
                  interval: 1,
                  line: 0,
                  variable: "",
                  function: "",
                })
              }
            >
              出力のみ
            </button>
            <button
              aria-pressed={config.light}
              onClick={() => update({ light: true })}
            >
              軽量履歴
            </button>
            <label>
              最大ステップ{" "}
              <input
                type="number"
                min={1}
                max={5000000}
                value={config.steps}
                onChange={(e) => update({ steps: +e.target.value })}
              />
            </label>
            <label>
              制限時間 (ms){" "}
              <input
                type="number"
                min={1}
                max={10000}
                value={config.timeout}
                onChange={(e) => update({ timeout: +e.target.value })}
              />
            </label>
            <button onClick={() => update(defaults)}>初期設定</button>
          </div>
          {config.light && (
            <>
              <div className="scale-row">
                <label>
                  変数{" "}
                  <input
                    placeholder="すべて"
                    value={config.variable}
                    onChange={(e) =>
                      update({ variable: e.target.value.trim() })
                    }
                  />
                </label>
                <label>
                  関数{" "}
                  <input
                    placeholder="すべて"
                    value={config.function}
                    onChange={(e) =>
                      update({ function: e.target.value.trim() })
                    }
                  />
                </label>
                <label>
                  ループ開始行{" "}
                  <input
                    type="number"
                    min={0}
                    value={config.line}
                    onChange={(e) => update({ line: +e.target.value })}
                  />
                </label>
                <label>
                  記録間隔{" "}
                  <input
                    type="number"
                    min={1}
                    max={5000000}
                    value={config.interval}
                    onChange={(e) => update({ interval: +e.target.value })}
                  />
                </label>
              </div>
              <small>
                0 行は全範囲。条件に合う最初の変更から指定間隔で最大 1
                万件を記録します。
              </small>
            </>
          )}
          <div className="scale-row">
            <button
              onClick={() => {
                if (
                  input !== stdin &&
                  !window.confirm("この画面で編集した入力を置き換えますか？")
                )
                  return;
                edit("200000\n" + "1 ".repeat(199999) + "1\n");
                reset();
              }}
            >
              20 万要素を生成
            </button>
            <button
              disabled={input === stdin}
              onClick={() => {
                edit(stdin);
                reset();
              }}
            >
              元の入力に戻す
            </button>
            <small>生成形式は N の後に 1 を N 個並べた整数列です。</small>
          </div>
          <div className="scale-io">
            <label>
              標準入力　{bytes.toLocaleString()} B
              <textarea
                aria-label="大規模実行の入力"
                spellCheck={false}
                wrap="off"
                value={input}
                onChange={(e) => {
                  edit(e.target.value);
                  reset();
                }}
              />
            </label>
            <label>
              <input
                type="checkbox"
                checked={judge}
                onChange={(e) => check(e.target.checked)}
              />{" "}
              期待出力と比較（厳密）
              <textarea
                aria-label="大規模実行の期待出力"
                value={expected}
                onChange={(e) => {
                  expect(e.target.value);
                  check(true);
                }}
              />
            </label>
          </div>
          <small>
            ここでの入力変更は閉じると破棄されます。上限は 500 万ステップ、10
            秒です。
          </small>
        </fieldset>
        <div className="scale-row">
          {running ? (
            <>
              <button onClick={stop}>停止</button>
              {running}
            </>
          ) : (
            <>
              <button
                className="case-run"
                disabled={invalid}
                onClick={() => run()}
              >
                実行・計測
              </button>
              <button disabled={invalid} onClick={() => run(true)}>
                rustc と照合
              </button>
            </>
          )}
          {invalid && (
            <span className="case-error">
              入力サイズと実行設定を確認してください
            </span>
          )}
        </div>
        <small>
          照合時のみ端末の rustc
          を起動します。信頼できる標準ライブラリのみのコードで利用してください。
          <br />
          事前に rustup target add wasm32-wasip1 が必要です。Wasm 実行は 2
          秒、64 MiB まで。
        </small>
        {error && (
          <pre className="case-error" role="alert">
            {error}
          </pre>
        )}
        {report && (
          <>
            <div className="scale-metrics" aria-live="polite">
              <div>
                評価時間<b>{report.ms.toFixed(2)} ms</b>
              </div>
              <div>
                実行ステップ<b>{report.steps.toLocaleString()}</b>
              </div>
              <div>
                評価プロセスのピーク RAM
                <b>
                  {report.peak
                    ? (report.peak / 1048576).toFixed(1) + " MiB"
                    : "取得不可"}
                </b>
              </div>
              <div>
                期待出力との比較
                <b data-status={match?.status}>{match?.status}</b>
              </div>
            </div>
            {match?.detail && (
              <span className="case-error">{match.detail}</span>
            )}
            <div className="scale-io">
              <label>
                標準出力
                <textarea readOnly value={report.output} />
              </label>
              {rust && (
                <label>
                  rustc　
                  <b data-status={rust.status}>
                    {rust.status === "AC" ? "一致" : "不一致"}
                  </b>{" "}
                  {rust.detail}
                  <textarea readOnly value={reference} />
                </label>
              )}
            </div>
            {config.light && <Details report={report} />}
          </>
        )}
      </div>
    </dialog>
  );
}
