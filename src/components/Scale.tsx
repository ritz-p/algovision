import { useEffect, useMemo, useRef, useState } from "react";
import license from "../../src-tauri/vendor/proconio/LICENSE-MIT?raw";
import { cancel } from "../engine";
import { charText } from "../playback/types";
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
  const [plane, setPlane] = useState(0);
  const [row, start] = useState(0),
    [col, left] = useState(0),
    [mode, setMode] = useState("");
  const offsets = a.row_offsets;
  const byRow = !!(a.cols || offsets);
  const width = offsets
      ? offsets.reduce(
          (max, end, i) => (i ? Math.max(max, end - offsets[i - 1]) : max),
          0,
        )
      : a.cols || 12,
    height = offsets
      ? offsets.length - 1
      : (a.plane_rows ?? Math.ceil(a.data.length / width));
  const planes = a.plane_rows && height ? a.data.length / (height * width) : 0;
  const kind = useMemo(() => guess(a), [a]);
  const view = mode || kind;
  const rows = windowed(a, row, col, plane);
  const maxRow = Math.max(0, (byRow ? height : a.data.length) - 1);
  const page = byRow ? 10 : 120;
  function move(n: number) {
    start(Math.max(0, Math.min(n, maxRow)));
  }
  return (
    <>
      <div className="scale-row">
        <strong>{a.name}</strong>
        {a.plane_rows && (
          <label>
            層（0始まり）
            <input
              type="number"
              min={0}
              max={Math.max(0, planes - 1)}
              value={plane}
              disabled={!planes}
              onChange={(e) =>
                setPlane(
                  Math.max(
                    0,
                    Math.min(planes - 1, Math.floor(+e.target.value)),
                  ),
                )
              }
            />
          </label>
        )}
        <span>
          {a.plane_rows ? planes + " × " : ""}
          {offsets
            ? height + " 行 · " + a.data.length.toLocaleString() + " 要素"
            : a.cols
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
          {byRow ? "先頭行" : "先頭位置"}{" "}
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
              <th>{byRow ? "行 / 列" : "添字"}</th>
              {Array.from(
                { length: Math.max(0, ...rows.map((cells) => cells.length)) },
                (_, i) => (
                  <th key={i}>{byRow ? col + i : "+" + i}</th>
                ),
              )}
            </tr>
          </thead>
          <tbody>
            {rows.map((cells, r) => (
              <tr key={r}>
                <th>{byRow ? row + r : row + r * width}</th>
                {cells.map(({ index, value }) => {
                  const display = a.bools
                    ? String(Boolean(value))
                    : a.chars
                      ? charText(value)
                      : value;
                  return (
                    <td
                      key={index}
                      title={
                        a.name +
                        (a.plane_rows ? "[" + plane + "]" : "") +
                        (offsets
                          ? "[" +
                            (row + r) +
                            "][" +
                            (index - offsets[row + r]) +
                            "]"
                          : a.cols
                            ? "[" +
                              (Math.floor(index / width) % height) +
                              "][" +
                              (index % width) +
                              "]"
                            : "[" + index + "]") +
                        " = " +
                        display
                      }
                      data-on={a.chars ? display !== "0" : value !== 0}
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
function Details({
  report,
  source,
  snapshot,
  restore,
  running,
}: {
  report: Report;
  source: string;
  snapshot?: Report;
  restore: (at: number) => void;
  running: boolean;
}) {
  const [pos, setPos] = useState(0),
    [at, setAt] = useState(report.changes[0]?.[0] ?? 1),
    [selected, pick] = useState(""),
    [byFunction, group] = useState(false);
  const state = snapshot ?? report;
  const { arrays } = state;
  const { changes } = report;
  const id = Math.max(
    0,
    arrays.findIndex((a) => a.name === selected),
  );
  const lines = source.split("\n");
  const load = Object.entries(
    byFunction ? report.functions : report.lines,
  ).sort((a, b) => b[1].steps - a[1].steps);
  function seek(i: number) {
    setPos(i);
    setAt(changes[i][0]);
  }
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
      <div className="scale-row">
        <label>
          復元ステップ{" "}
          <input
            type="number"
            min={1}
            max={report.steps}
            value={at}
            onChange={(e) => setAt(+e.target.value)}
          />
        </label>
        <button
          disabled={
            running || !Number.isInteger(at) || at < 1 || at > report.steps
          }
          onClick={() => restore(at)}
        >
          ここまで復元
        </button>
        <button disabled={running || !snapshot} onClick={() => restore(0)}>
          終了時に戻す
        </button>
        <b>表示中　#{state.steps.toLocaleString()}</b>
        {!!report.checkpoints?.length && (
          <select
            disabled={running}
            aria-label="チェックポイント"
            value={
              report.checkpoints.some((c) => c.steps === snapshot?.steps)
                ? snapshot?.steps
                : ""
            }
            onChange={(e) => {
              const step = Number(e.target.value);
              if (step) {
                setAt(step);
                restore(step);
              }
            }}
          >
            <option value="">
              チェックポイント（{report.checkpoints.length} 件）
            </option>
            {report.checkpoints.map((c) => (
              <option key={c.steps} value={c.steps}>
                #{c.steps.toLocaleString()} へ
              </option>
            ))}
          </select>
        )}
        <small>
          保存済みの位置は即時復元し、それ以外は再実行します。判定は全体の結果です。
        </small>
      </div>
      <div className="scale-values">
        {state.scalars.map(([name, value]) => (
          <code key={name}>
            {name} = {value}
          </code>
        ))}
      </div>
      <details className="load-panel">
        <summary>実行負荷の内訳　行別・関数別</summary>
        <div className="scale-row">
          <button aria-pressed={!byFunction} onClick={() => group(false)}>
            行別
          </button>
          <button aria-pressed={byFunction} onClick={() => group(true)}>
            関数別
          </button>
          <small>
            全実行のステップ数順。回数は文の実行開始または関数の呼び出しです。
          </small>
        </div>
        <div className="load-table">
          <table>
            <thead>
              <tr>
                <th>{byFunction ? "関数" : "行"}</th>
                <th>回数</th>
                <th>ステップ</th>
                <th>構成比</th>
                {!byFunction && <th>コード</th>}
              </tr>
            </thead>
            <tbody>
              {load.map(([name, v]) => (
                <tr key={name}>
                  <td>{name}</td>
                  <td>{v.hits.toLocaleString()}</td>
                  <td>{v.steps.toLocaleString()}</td>
                  <td>
                    <meter value={v.steps} max={report.steps} />{" "}
                    {((100 * v.steps) / report.steps).toFixed(1)}%
                  </td>
                  {!byFunction && (
                    <td>
                      <code>{lines[+name - 1]}</code>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </details>
      {arrays.length > 0 && (
        <>
          <div className="scale-row">
            <strong>{snapshot ? "復元した配列" : "実行終了時の配列"}</strong>
            <select
              aria-label="表示する配列"
              value={id}
              onChange={(e) => pick(arrays[+e.target.value].name)}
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
          <ArrayView key={id + ":" + state.steps} a={arrays[id]} />
        </>
      )}
      {state.omitted > 0 && (
        <small>保存上限のため {state.omitted} 個の配列を省略しました。</small>
      )}
    </>
  );
}
export function Scale({
  light = false,
  source,
  stdin,
  close,
}: {
  light?: boolean;
  source: string;
  stdin: string;
  close: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null),
    task = useRef<AbortController | undefined>(undefined);
  const [config, set] = useState({ ...defaults, light }),
    [input, edit] = useState(stdin),
    [expected, expect] = useState(""),
    [judge, check] = useState(false);
  const [report, show] = useState<Report>(),
    [snapshot, setSnapshot] = useState<Report>(),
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
  const recent = useRef<Report[]>([]);
  function reset() {
    recent.current = [];
    setSnapshot(undefined);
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
  async function run(compare = false, at = 0) {
    if (!at) reset();
    else {
      warn("");
      const saved =
        report?.checkpoints?.find((c) => c.steps === at) ??
        recent.current.find((c) => c.steps === at);
      if (saved && report) {
        setSnapshot({ ...report, ...saved, stopped: true });
        return;
      }
    }
    const controller = new AbortController();
    task.current = controller;
    const signal = controller.signal;
    busy(at ? "復元中…" : "評価中…");
    try {
      const r = await profile(source, input, { ...config, at });
      if (signal.aborted) return;
      if (at) {
        setSnapshot(r);
        recent.current = [r, ...recent.current].slice(0, 3);
        return;
      }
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
        <span>配列 40 万要素 ・ 標準入力 4 MiB まで</span>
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
          を起動します。信頼できるコードのみで利用してください。proconio の
          input! は同梱した公式クレート 0.5.0 で照合します。
          <details>
            <summary>proconio ライセンス</summary>
            <pre style={{ whiteSpace: "pre-wrap" }}>{license}</pre>
          </details>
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
            {config.light && (
              <Details
                report={report}
                source={source}
                running={!!running}
                snapshot={snapshot}
                restore={(at) =>
                  at ? void run(false, at) : setSnapshot(undefined)
                }
              />
            )}
          </>
        )}
      </div>
    </dialog>
  );
}
