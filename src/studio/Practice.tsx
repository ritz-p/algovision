import { useState } from "react";
import { estimate } from "../comparison/estimate";
import { measurements } from "../comparison/metrics";
import { execute } from "../engine";
import { inputs, patchInput } from "./input";
import { useSession } from "../store";
import type { History } from "../playback/history";

export const scales = [2, 4, 6, 8, 12, 16, 20, 24];
export function predict(h: History, at: number) {
  for (let i = at; i < h.events.length; i++) {
    const e = h.events[i];
    const question = (label: string, value: number, reason: string) => ({
      label,
      value,
      reason,
      line: e.line,
      step: e.step,
    });
    if (e.kind === "ArraySwap") {
      const a = h.at(i).vars.findLast((v) => v.name === e.name)?.value;
      if (Array.isArray(a) && e.left !== e.right)
        return question(
          e.name + "[" + e.left + "] の交換後の値",
          a[e.right],
          "位置 " + e.right + " から位置 " + e.left + " に移ります。",
        );
    }
    if (
      (e.kind === "VariableChanged" && typeof e.value === "number") ||
      (e.kind === "ArrayWrite" && e.value !== null)
    ) {
      const name =
        e.kind === "ArrayWrite" ? e.name + "[" + e.index + "]" : e.name;
      const old = h.at(i).vars.findLast((v) => v.name === e.name)?.value;
      const before =
        Array.isArray(old) && e.kind === "ArrayWrite" ? old[e.index] : old;
      return question(
        name + " の更新後の値",
        Number(e.value),
        "更新前 " +
          (before ?? "未設定") +
          " → " +
          e.value +
          "　" +
          (e.flow?.expression ?? ""),
      );
    }
    if (e.kind === "FunctionReturned" && typeof e.result === "number")
      return question(
        e.function + " の戻り値",
        e.result,
        "呼び出し #" + e.id + " の戻り値です。",
      );
  }
}
export function Practice({ lock }: { lock: (b: boolean) => void }) {
  const { source, history, step, seek, sample, inputs: stdin } = useSession();
  const [guess, input] = useState(""),
    [graded, grade] = useState(false);
  const fields = inputs(source).filter((f) => !f.matrix && f.data[0].length);
  const [index, pick] = useState(0),
    [direction, order] = useState("降順");
  const [rows, show] = useState<
    { n: number; events: number; comparisons: number; space: number }[]
  >([]);
  const [status, message] = useState(""),
    [busy, set] = useState(false);
  const q = predict(history, step);
  const reset = () => {
    show([]);
    message("");
  };
  async function measure() {
    lock(true);
    set(true);
    reset();
    try {
      const field = fields[index],
        list = [];
      for (const n of scales) {
        message("n = " + n + " を計測中…");
        const values = Array.from({ length: n }, (_, i) =>
          direction === "昇順"
            ? i + 1
            : direction === "降順"
              ? n - i
              : field.data[0][i % field.data[0].length],
        );
        const result = await execute(
          patchInput(source, field, [values]),
          stdin[sample],
        );
        if ("Err" in result)
          throw Error("n = " + n + " で停止　" + result.Err.message);
        const { comparisons, space } = measurements(result.Ok).at(-1)!;
        list.push({ n, events: result.Ok.length, comparisons, space });
      }
      show(list);
      message("");
    } catch (e) {
      message(String(e));
    } finally {
      set(false);
      lock(false);
    }
  }
  const fit = (key: "events" | "space") =>
    estimate(
      rows.map((r) => r.n),
      rows.map((r) => r[key]),
    );
  return (
    <div className="practice">
      <section>
        <h3>
          次の更新を予測　<small>ステップ {step}</small>
        </h3>
        {q ? (
          <>
            <p>
              {q.line} 行目　{q.label} は？
            </p>
            <pre>{source.split("\n")[q.line - 1]}</pre>
            <div className="studio-row">
              <input
                type="number"
                aria-label="予測した値"
                value={guess}
                onChange={(e) => {
                  input(e.target.value);
                  grade(false);
                }}
              />
              <button disabled={!guess} onClick={() => grade(true)}>
                判定する
              </button>
            </div>
            {graded && (
              <>
                <p role="status">
                  {+guess === q.value ? "正解" : "答えは " + q.value}　
                  {q.reason}
                </p>
                <button
                  onClick={() => {
                    seek(q.step);
                    input("");
                    grade(false);
                  }}
                >
                  この更新へ進む
                </button>
              </>
            )}
          </>
        ) : (
          <p>この先に出題できる更新はありません。</p>
        )}
        <p>
          現在の位置から次の整数の更新・交換・戻り値を探します。移動後、実験ツールを閉じるとその時点の図を確認できます。
        </p>
        {history.events.length > 0 && (
          <button
            onClick={() => {
              seek(0);
              grade(false);
              input("");
            }}
          >
            先頭から出題
          </button>
        )}
      </section>
      <section>
        <h3>現在のコードの計算量を推定</h3>
        {fields.length ? (
          <>
            <div className="studio-row">
              <select
                disabled={busy}
                aria-label="測定する配列"
                value={index}
                onChange={(e) => {
                  pick(+e.target.value);
                  reset();
                }}
              >
                {fields.map((f, i) => (
                  <option key={i} value={i}>
                    {f.name}
                  </option>
                ))}
              </select>
              <select
                disabled={busy}
                aria-label="測定データ"
                value={direction}
                onChange={(e) => {
                  order(e.target.value);
                  reset();
                }}
              >
                {["降順", "昇順", "入力の繰り返し"].map((x) => (
                  <option key={x}>{x}</option>
                ))}
              </select>
              <button disabled={busy} onClick={measure}>
                8 サイズで実測
              </button>
            </div>
            <p role="status">{status}</p>
            {!!rows.length && (
              <>
                <p>
                  履歴数　{fit("events")}
                  <br />
                  最大空間　{fit("space")}
                </p>
                <table className="theory">
                  <thead>
                    <tr>
                      <th>n</th>
                      <th>履歴数</th>
                      <th>比較</th>
                      <th>最大空間</th>
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((r) => (
                      <tr key={r.n}>
                        <td>{r.n}</td>
                        <td>{r.events}</td>
                        <td>{r.comparisons}</td>
                        <td>{r.space}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </>
            )}
            <p>
              選んだ初期配列だけを差し替えて測定します。履歴数と生存中の変数・要素・呼び出し枠の最大数を曲線に当てはめた推定です。固定長のループや入力の偏りで結果は変わります。
            </p>
          </>
        ) : (
          <p>main 直下に整数を列挙した一次元配列を用意してください。</p>
        )}
      </section>
    </div>
  );
}
