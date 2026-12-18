import { useEffect, useRef, useState } from "react";
import { samples } from "../samples";
import { format } from "../playback/types";
import { History } from "../playback/history";
import { cancel, execute } from "../engine";
import { countAt } from "../playback/calls";
export function sources(n: number) {
  if (!Number.isInteger(n) || n < 2 || n > 10)
    throw Error("2 ～ 10 の整数を指定してください");
  const file = (id: string) =>
    samples.find((s) => s.file === id + ".rs")!.source;
  return [
    file("fibonacci").replace("fib(5)", "fib(" + n + ")"),
    file("memo")
      .replace("[-1;8]", "[-1;" + (n + 1) + "]")
      .replace("fib(7,", "fib(" + n + ","),
  ];
}
export function summary(h: History, round: number) {
  const { nodes, hits } = h.tree;
  const time = nodes[round]?.entry.step
    ? nodes[round].entry.step - 1
    : h.events.length;
  const show = nodes.slice(0, countAt(nodes, time));
  const seen = new Set(),
    cached = hits.filter((n) => n.exit!.step <= time);
  const repeated = show.filter((n) => {
    const k = n.entry.args[0][1];
    if (seen.has(k)) return true;
    seen.add(k);
    return false;
  });
  const done = round >= nodes.length;
  return {
    show,
    time,
    cached,
    repeated,
    result: done ? nodes[0]?.exit?.result : undefined,
  };
}
function Diagram({
  h,
  round,
  index,
}: {
  h: History;
  round: number;
  index: number;
}) {
  const { show, time, cached, repeated, result } = summary(h, round);
  const { maxDepth, columns, ids } = h.tree;
  const width = Math.max(405, columns * 43),
    height = Math.max(285, maxDepth * 44);
  const host = useRef<HTMLDivElement>(null);
  const xy = (id: number) => {
    const a = ids.get(id)!;
    return {
      x: ((a.column + 0.5) * width) / columns,
      y: ((a.depth - 0.5) * height) / maxDepth,
    };
  };
  const last = show.at(-1)?.entry.id;
  useEffect(() => {
    if (host.current) {
      const el = host.current;
      el.scrollLeft = last ? xy(last).x - el.clientWidth / 2 : 0;
    }
  }, [last, h]);
  return (
    <div>
      <h3>
        {index ? "メモ化再帰" : "通常の再帰"}
        <b>{result !== undefined ? "答え " + result : "計算中"}</b>
      </h3>
      <p>
        呼び出し <b>{show.length}</b>　重複 <b>{repeated.length}</b>
        　保存値を再利用 <b>{cached.length}</b>
      </p>
      <div className="memo-tree" ref={host}>
        <svg
          viewBox={"0 0 " + width + " " + height}
          style={{
            display: "block",
            width: "100%",
            minWidth: columns > 14 ? width : 0,
            maxHeight: height + 35,
          }}
        >
          {show.map(({ entry: e }) => {
            if (!e.parent) return null;
            const a = xy(e.parent),
              b = xy(e.id);
            return (
              <line
                key={e.id}
                x1={a.x}
                y1={a.y}
                x2={b.x}
                y2={b.y}
                stroke="#465f80"
                strokeWidth={2}
              />
            );
          })}
          {show.map((node) => {
            const e = node.entry,
              end = node.exit && node.exit.step <= time,
              { x, y } = xy(e.id);
            const c = cached.includes(node)
              ? "#56edb9"
              : repeated.includes(node)
                ? "#ffc469"
                : "#92b8ff";
            return (
              <g key={e.id}>
                <circle
                  cx={x}
                  cy={y}
                  r={19}
                  fill={end ? "#1b293e" : "#374e76"}
                  stroke={c}
                  strokeWidth={2}
                />
                <text
                  x={x}
                  y={end ? y - 1 : y + 4}
                  fill={c}
                  fontSize={12}
                  textAnchor="middle"
                >
                  f({format(e.args[0][1])})
                </text>
                {end && (
                  <text
                    x={x}
                    y={y + 12}
                    textAnchor="middle"
                    fontSize={11}
                    fill="white"
                  >
                    {String(node.exit?.result)}
                  </text>
                )}
              </g>
            );
          })}
        </svg>
      </div>
    </div>
  );
}
export function Memo() {
  const [n, set] = useState(6),
    [traces, show] = useState<History[]>([]),
    [error, fail] = useState(""),
    [round, seek] = useState(0),
    [playing, play] = useState(false);
  const end = Math.max(0, ...traces.map((t) => t.tree.nodes.length));
  useEffect(() => {
    let active = true,
      done = false;
    show([]);
    play(false);
    seek(0);
    fail("");
    async function load() {
      const out: History[] = [];
      for (const program of sources(n)) {
        const res = await execute(program);
        if (!active) return;
        if ("Err" in res) throw Error(res.Err.message);
        out.push(new History(res.Ok));
      }
      done = true;
      show(out);
      seek(Math.min(8, out[1].tree.nodes.length));
    }
    load().catch((e) => {
      if (active) fail(String(e));
    });
    return () => {
      active = false;
      if (!done) cancel();
    };
  }, [n]);
  useEffect(() => {
    if (!playing) return;
    if (round >= end) {
      play(false);
      return;
    }
    const timer = setTimeout(() => seek(round + 1), 360);
    return () => clearTimeout(timer);
  }, [round, playing, end]);
  function move(i: number) {
    play(false);
    seek(i);
  }
  return (
    <>
      <div className="studio-row">
        <label>
          フィボナッチ数列　n ={" "}
          <select
            aria-label="再帰の入力"
            value={n}
            onChange={(e) => set(Number(e.target.value))}
          >
            {[2, 3, 4, 5, 6, 7, 8, 9, 10].map((i) => (
              <option key={i}>{i}</option>
            ))}
          </select>
        </label>{" "}
        <small>黄は同じ引数の再訪、緑は保存値を返した呼び出しです。</small>
      </div>
      {error ? (
        <p role="alert">{error}</p>
      ) : !end ? (
        <p>実行記録を作成中…</p>
      ) : (
        <>
          <div className="memo-pair">
            {traces.map((h, i) => (
              <Diagram key={i} index={i} h={h} round={round} />
            ))}
          </div>
          <div className="studio-row">
            <button onClick={() => move(0)}>先頭</button>
            <button
              className="run"
              onClick={() => {
                if (round === end) seek(0);
                play(!playing);
              }}
            >
              {playing ? "一時停止" : "再生"}
            </button>
            <input
              aria-label="呼び出し回数"
              type="range"
              min={0}
              max={end}
              value={round}
              onChange={(e) => move(Number(e.target.value))}
            />
            {round} / {end}
            <button onClick={() => move(end)}>末尾</button>
          </div>
          <small>
            呼び出しごとに進み、先に終わった側は結果を保持します。ノード下段は戻り値です。
          </small>
        </>
      )}
    </>
  );
}
