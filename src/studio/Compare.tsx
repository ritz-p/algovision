import { Generate } from "../comparison/Generate";
import { useEffect, useRef, useState } from "react";
import { cancel, execute } from "../engine";
import {
  frame,
  parseData,
  program,
  replay,
  sorts,
  type Run,
} from "../comparison/runner";
import { metricHelp } from "../comparison/metrics";
import { History } from "../playback/history";
import { sources } from "./Memo";

export function dpPrograms(n: number) {
  return [
    sources(n)[1],
    `fn main() {
    let mut cache=vec![-1;${n + 1}];
    cache[0]=0;
    cache[1]=1;
    for i in 2..${n + 1} { cache[i]=cache[i-1]+cache[i-2]; }
    println!("答え = {}",cache[${n}]);
}`,
  ];
}
export function states(history: History) {
  const hits = new Map(
    history.tree.hits.map((node) => [
      node.exit!.step,
      Number(node.entry.args[0][1]),
    ]),
  );
  const frames = [{ index: -1, values: [] as number[], reuse: 0, hit: false }];
  for (const e of history.events) {
    const last = frames.at(-1)!;
    if (e.kind === "ArrayWrite" && e.name === "cache" && e.value !== null) {
      const values = last.values.slice();
      values[e.index] = e.value;
      frames.push({ ...last, index: e.index, values, hit: false });
    } else if (hits.has(e.step))
      frames.push({
        ...last,
        index: hits.get(e.step)!,
        hit: true,
        reuse: last.reuse + 1,
      });
  }
  return frames;
}
function Graph({
  frames,
  step,
  n,
  title,
}: {
  frames: ReturnType<typeof states>;
  step: number;
  n: number;
  title: string;
}) {
  const state = frames[Math.min(frames.length - 1, step)],
    x = (i: number) => 36 + 80 * i,
    y = (i: number) => (i % 2 ? 115 : 34);
  const nodes = Array.from({ length: n + 1 }, (_, i) => i);
  return (
    <div>
      <h3>
        {title}{" "}
        <b>
          計算 {Math.min(step, frames.length - 1) - state.reuse}　再利用{" "}
          {state.reuse}　答え {state.values[n] ?? "–"}
        </b>
      </h3>
      <svg
        aria-label={title}
        width="100%"
        style={{ maxHeight: 165 }}
        viewBox={"0 0 " + (80 * n + 72) + " 156"}
      >
        {nodes
          .slice(2)
          .map((i) =>
            [i - 1, i - 2].map((j) => (
              <line
                key={i + "-" + j}
                x1={x(j)}
                y1={y(j)}
                x2={x(i)}
                y2={y(i)}
                stroke={i === state.index ? "#ffcd77" : "#485674"}
                strokeWidth="2"
              />
            )),
          )}
        {nodes.map((i) => (
          <g key={i} transform={"translate(" + x(i) + " " + y(i) + ")"}>
            <circle
              r="30"
              fill={
                state.index === i
                  ? state.hit
                    ? "#695191"
                    : "#754622"
                  : state.values[i] !== undefined
                    ? "#10634f"
                    : "#24344d"
              }
              stroke="#96b2d4"
            />
            <text y="-6" fontSize="12" fill="#e4ecff" textAnchor="middle">
              F({i})
            </text>
            <text y="15" fontSize="17" fill="white" textAnchor="middle">
              {state.values[i] ?? "?"}
            </text>
          </g>
        ))}
      </svg>
    </div>
  );
}
type Results = { sorts: Run[]; dp: ReturnType<typeof states>[]; n: number };
const cost = ["O(n²)", "O(n²)", "O(n²)", "平均 O(n log n)", "O(n log n)"];
export function Compare({ dp }: { dp: boolean }) {
  const [value, input] = useState(dp ? "7" : "8, 3, 6, 2, 9, 1, 4"),
    [data, show] = useState<Results>(),
    [step, seek] = useState(0),
    [playing, play] = useState(false),
    [busy, wait] = useState(false),
    [error, report] = useState("");
  const running = useRef(false);
  useEffect(
    () => () => {
      if (running.current) {
        running.current = false;
        cancel();
      }
    },
    [],
  );
  const end = data
    ? Math.max(
        ...data.sorts.map((r) => r.points.length),
        ...data.dp.map((f) => f.length),
      ) - 1
    : 0;
  useEffect(() => {
    if (!playing) return;
    if (step >= end) {
      play(false);
      return;
    }
    const timer = setTimeout(() => seek(step + 1), dp ? 640 : 220);
    return () => clearTimeout(timer);
  }, [playing, step, end, dp]);
  async function run() {
    if (running.current) return;
    running.current = true;
    wait(true);
    report("");
    seek(0);
    play(false);
    show(undefined);
    try {
      const values = dp ? [] : parseData(value),
        n = Number(value);
      const codes = dp
        ? dpPrograms(n)
        : sorts.map((_, i) => program(i, values));
      const result: Results = { n, sorts: [], dp: [] };
      for (const code of codes) {
        const trace = await execute(code);
        if (!running.current) return;
        if ("Err" in trace) throw Error(trace.Err.message);
        if (dp) result.dp.push(states(new History(trace.Ok)));
        else result.sorts.push(replay(trace.Ok));
      }
      show(result);
      play(true);
    } catch (e) {
      report(String(e));
    } finally {
      running.current = false;
      wait(false);
    }
  }
  return (
    <>
      <h3>
        {dp ? "フィボナッチ数列の状態遷移" : "5 種類のソートを同時に比較"}
      </h3>
      <div className="studio-row">
        <label>{dp ? "n（2〜10）" : "整数列"}</label>
        <input
          aria-label={dp ? "項番号" : "共通の整数列"}
          value={value}
          disabled={busy}
          onChange={(e) => {
            input(e.target.value);
            show(undefined);
            play(false);
          }}
          style={{ flex: 1 }}
        />
        <button className="run" onClick={run} disabled={busy}>
          {busy ? "実行中…" : "比較を開始"}
        </button>
      </div>
      {!dp && (
        <Generate
          disabled={busy}
          onInput={(next) => {
            input(next);
            show(undefined);
            play(false);
            report("");
          }}
        />
      )}
      {error && <p role="alert">{error}</p>}
      {data && (
        <>
          <div className="studio-row">
            <button
              onClick={() => {
                if (step === end) seek(0);
                play(!playing);
              }}
            >
              {playing ? "一時停止" : "再生"}
            </button>
            <input
              type="range"
              aria-label="比較の進行"
              min={0}
              max={end}
              value={step}
              onChange={(e) => {
                play(false);
                seek(Number(e.target.value));
              }}
            />
            {step} / {end}
          </div>
          {data.dp.map((frames, i) => (
            <Graph
              key={i}
              n={data.n}
              step={step}
              frames={frames}
              title={i ? "ボトムアップ DP" : "メモ化探索"}
            />
          ))}
          {data.sorts.map((r, i) => {
            const f = frame(r, step),
              p = f.point;
            return (
              <div className="race" key={i}>
                <div>
                  <b>{sorts[i].name}</b>
                  <small>{cost[i]}</small>
                </div>
                <div>
                  {f.data.map((a, j) => (
                    <span
                      key={j}
                      className={f.active.includes(j) ? "active" : ""}
                    >
                      {a}
                    </span>
                  ))}
                  <small>
                    {f.name}　比較 {p.comparisons}　交換 {p.swaps}　更新{" "}
                    {p.writes}　最大空間 {p.space}　履歴 {p.step}
                  </small>
                </div>
              </div>
            );
          })}
        </>
      )}
      <p>
        {dp
          ? "F(i) は左の2状態に依存します。計算または再利用ごとに進み、橙は書き込み、紫は保存値の再利用、緑は計算済みです。"
          : "操作ごとに同期します。O は一般的な時間計算量です。" +
            metricHelp +
            " 空間はバイト数ではありません。"}
      </p>
    </>
  );
}
