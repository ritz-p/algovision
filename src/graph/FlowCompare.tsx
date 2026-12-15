import { useEffect, useState } from "react";
import { execute } from "../engine";
import { Network } from "../visualization/Network";
import {
  augmentations,
  exampleCapacity,
  flowSource,
  solvers,
  type Input,
} from "./flow";
import { ChevronLeft, ChevronRight, SkipForward, SkipBack } from "lucide-react";
type Series = ReturnType<typeof augmentations>;
const preset = exampleCapacity();
export function FlowCompare({ graph }: { graph: Input }) {
  const [example, choose] = useState(true),
    [remaining, show] = useState(false);
  const [index, move] = useState(0),
    [playing, play] = useState(false);
  const [series, set] = useState<Series[]>([]),
    [error, warn] = useState("");
  const g = example ? preset : graph;
  useEffect(() => {
    let alive = true;
    set([]);
    move(0);
    play(false);
    warn("");
    async function load() {
      const runs: Series[] = [];
      for (const id of solvers) {
        const source = flowSource(id, g);
        const result = await execute(source);
        if (!alive) return;
        if ("Err" in result) throw Error(id + "　" + result.Err.message);
        runs.push(augmentations(source, result.Ok));
      }
      if (runs[0].at(-1)?.total !== runs[1].at(-1)?.total)
        throw Error("最大流が一致しません");
      set(runs);
    }
    load().catch((e) => {
      if (alive) warn(String(e.message));
    });
    return () => {
      alive = false;
    };
  }, [g]);
  const end = Math.max(0, ...series.map((s) => s.length - 1));
  useEffect(() => {
    if (!playing) return;
    const id = setTimeout(() => {
      if (index >= end) play(false);
      else move(index + 1);
    }, 950);
    return () => clearTimeout(id);
  }, [index, playing, end]);
  function seek(n: number) {
    play(false);
    move(n);
  }
  return (
    <div className="flow-compare">
      <div className="g-row g-setup">
        <select
          value={example ? "preset" : "edited"}
          aria-label="容量の入力"
          onChange={(e) => choose(e.target.value === "preset")}
        >
          <option value="preset">最大流のサンプル</option>
          <option value="edited">編集中のグラフ（重みを容量に使用）</option>
        </select>
        <span>
          始点 {g.start}　→　終点 {g.goal}
        </span>
        <span className="spacer" />
        <button onClick={() => show(!remaining)} aria-pressed={remaining}>
          {remaining ? "残余容量" : "流量 / 容量"} ⇄
        </button>
      </div>
      {!series.length ? (
        <div className="empty">{error || "2 手法を実行中…"}</div>
      ) : (
        <>
          <div className="g-pair">
            {series.map((frames, i) => {
              const round = Math.min(index, frames.length - 1),
                f = frames[round];
              return (
                <article key={i}>
                  <div className="g-row">
                    <strong>{i ? "Dinic" : "Ford-Fulkerson"}</strong>
                    <span className="spacer" />
                    <span>
                      {round === frames.length - 1 ? "完了" : "増加経路を探索"}
                    </span>
                  </div>
                  <Network
                    comparison
                    mode="graph"
                    v={{
                      name: "capacity",
                      scope: 0,
                      type: "matrix",
                      value: g.weights,
                      cols: Math.sqrt(g.weights.length),
                      changed: 0,
                    }}
                    info={f}
                    remaining={remaining}
                  />
                  <div className="g-stats">
                    <span>
                      増加回数<b>{round}</b>
                    </span>
                    <span>
                      増分<b>{index > round ? 0 : (f.delta ?? 0)}</b>
                    </span>
                    <span>
                      総流量<b>{f.total}</b>
                    </span>
                  </div>
                  <div className="g-row">
                    <span className="muted">直近の経路</span>
                    <code>{f.path.join(" → ") || "—"}</code>
                  </div>
                </article>
              );
            })}
          </div>
          <div className="g-key g-row">
            増加経路 1
            本ごとに同期　・　先に終了した側は最終状態を維持　・　流量表示の破線は逆辺
          </div>
          <div className="g-controls g-row">
            <button title="先頭" onClick={() => seek(0)}>
              <SkipBack size={16} />
            </button>
            <button
              title="前へ"
              disabled={!index}
              onClick={() => seek(index - 1)}
            >
              <ChevronLeft size={16} />
            </button>
            <button
              className="play"
              disabled={!end}
              onClick={() => {
                if (!playing && index === end) move(0);
                play(!playing);
              }}
            >
              {playing ? "一時停止" : "再生"}
            </button>
            <button
              title="次へ"
              disabled={index >= end}
              onClick={() => seek(index + 1)}
            >
              <ChevronRight size={16} />
            </button>
            <button title="末尾" onClick={() => seek(end)}>
              <SkipForward size={16} />
            </button>
            <input
              type="range"
              min="0"
              max={end}
              value={index}
              aria-label="増加ステップ"
              onChange={(e) => seek(+e.target.value)}
            />
            <code>
              {index} / {end}
            </code>
          </div>
        </>
      )}
    </div>
  );
}
