import { useEffect, useRef, useState } from "react";
import { execute } from "../engine";
import { sorts, program, replay } from "../comparison/runner";
const sizes = [4, 8, 12, 16];
type Result = { n: number; comparisons: number; swaps: number };
export function predicted(n: number, insertion: boolean, ascending: boolean) {
  return insertion && ascending ? n - 1 : (n * (n - 1)) / 2;
}
export function Theory() {
  const [index, pick] = useState(0),
    [asc, order] = useState(false),
    [guess, answer] = useState(""),
    [rows, show] = useState<Result[]>([]),
    [busy, lock] = useState(false),
    [error, fail] = useState("");
  const active = useRef(false);
  useEffect(() => {
    active.current = true;
    return () => {
      active.current = false;
    };
  }, []);
  const insertion = sorts[index].file === "insertion_sort.rs",
    linear = insertion && asc;
  const formula = linear ? "n − 1" : "n(n − 1) / 2";
  const reset = () => {
    show([]);
    answer("");
    fail("");
  };
  async function grade() {
    lock(true);
    fail("");
    const out: Result[] = [];
    try {
      for (const n of sizes) {
        const data = Array.from({ length: n }, (_, i) => (asc ? i + 1 : n - i));
        const r = await execute(program(index, data));
        if (!active.current) return;
        if ("Err" in r) throw Error(r.Err.message);
        const point = replay(r.Ok).points.at(-1)!;
        out.push({ n, comparisons: point.comparisons, swaps: point.swaps });
      }
      show(out);
    } catch (e) {
      fail(String(e));
    } finally {
      lock(false);
    }
  }
  const last = rows.at(-1);
  return (
    <>
      <h3>配列の比較は何回？</h3>
      <div className="studio-row">
        <select
          aria-label="計算量の手法"
          disabled={busy}
          value={index}
          onChange={(e) => {
            reset();
            pick(+e.target.value);
          }}
        >
          {sorts.slice(0, 3).map((s, i) => (
            <option value={i} key={i}>
              {s.name}
            </option>
          ))}
        </select>
        <select
          aria-label="入力の順序"
          disabled={busy}
          value={Number(asc)}
          onChange={(e) => {
            reset();
            order(!!+e.target.value);
          }}
        >
          <option value={0}>降順</option>
          <option value={1}>昇順</option>
        </select>
      </div>
      <p>
        1 から 16 までを{asc ? "昇順" : "降順"}
        に並べた入力を整列します。配列要素の比較回数を予想してください。ループ条件と添字だけの比較は数えません。
      </p>
      <div className="studio-row">
        <input
          aria-label="予想回数"
          type="number"
          min="0"
          placeholder="予想回数"
          value={guess}
          disabled={busy}
          onChange={(e) => {
            show([]);
            answer(e.target.value);
          }}
        />
        <button disabled={busy || !/^\d+$/.test(guess)} onClick={grade}>
          {busy ? "計測中…" : "実測して答え合わせ"}
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
      {last && (
        <>
          <h3 role="status">
            {last.comparisons === Number(guess)
              ? "正解！"
              : "予想 " + guess + " 回"}
            　実測 {last.comparisons} 回
          </h3>
          <p>
            {linear
              ? "すでに整列済みなので各要素を一度比較して止まります。"
              : "比較回数は 1 から n − 1 までの和です。"}
            　{formula}　{linear ? "Θ(n)" : "Θ(n²)"}
            。標準サンプルをサイズごとに実行した結果です。
          </p>
          <table className="theory">
            <thead>
              <tr>
                <th>n</th>
                <th>理論値</th>
                <th>実測値</th>
                <th>比較回数</th>
                <th>交換</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.n}>
                  <td>{r.n}</td>
                  <td>{predicted(r.n, insertion, asc)}</td>
                  <td>{r.comparisons}</td>
                  <td>
                    <div
                      style={{
                        height: 10,
                        background: "var(--mint)",
                        width: (100 * r.comparisons) / last.comparisons + "%",
                      }}
                    />
                  </td>
                  <td>{r.swaps}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </>
  );
}
