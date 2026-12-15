import { counterexample } from "./search";
import { Generate } from "./Generate";
import { Difference } from "./Difference";
import { estimate } from "./estimate";
import { useSession } from "../store";
import type { Custom } from "./runner";
const title = (id: number, i: number) =>
  sorts[id]?.name ?? "自作 " + (i ? "B" : "A");
const drafts: Custom[] = [0, 1].map((i) => ({
  source: sorts[i].source,
  input: "arr",
  output: "",
}));
import { useRef, useEffect, useState } from "react";
import {
  Play,
  Pause,
  ChevronLeft,
  ChevronRight,
  X,
  RotateCcw,
} from "lucide-react";
import { labels, metricHelp, type Metric } from "./metrics";
import { Spark } from "./Charts";
import {
  frame,
  parseData,
  sorts,
  evaluatePair,
  sizes,
  type Pair,
  type Growth,
} from "./runner";
import { cancel } from "../engine";
import { detail, labels as actions } from "../playback/describe";

import "./comparison.css";

const palette = ["#7eabff", "#5be2be"];
function Bars({
  data,
  active,
  limit,
  signed,
}: {
  data: number[];
  active: number[];
  limit: number;
  signed: boolean;
}) {
  const pos = signed ? 85 : 132;
  const scale = (pos === 85 ? 55 : 100) / limit;
  const gap = 580 / Math.max(1, data.length);
  return (
    <svg viewBox="0 0 600 166" role="img" aria-label={data.join(", ")}>
      <path d={"M8 " + pos + " H592"} stroke="#5d6983" />
      {!data.length && (
        <text x="300" y="80" fill="currentColor">
          空の配列 [ ]
        </text>
      )}
      {data.map((n, i) => {
        const h = Math.abs(n) * scale,
          left = 10 + gap * (i + 0.5),
          w = Math.min(gap * 0.74, 65);
        return (
          <g
            key={i}
            fill={active.includes(i) ? "var(--yellow)" : "currentColor"}
          >
            <rect
              x={left - w / 2}
              y={n > 0 ? pos - h : pos}
              width={w}
              height={Math.max(2, h)}
              rx="3"
              opacity={active.includes(i) ? 1 : 0.8}
            />
            <text
              x={left}
              y={n < 0 ? pos + h + 15 : pos - h - 7}
              fontSize={Math.min(
                16,
                (gap * 1.5) / Math.max(1, String(n).length),
              )}
            >
              {n}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
function GrowthChart({
  rows,
  metric,
  indices,
}: {
  rows: Growth;
  metric: Metric;
  indices: number[];
}) {
  const max = Math.max(
    1,
    ...rows.flatMap((r) => r.values.map((m) => m[metric])),
  );
  const x = (n: number) =>
    35 + ((n - 1) * 555) / Math.max(1, rows.at(-1)!.n - 1);
  const y = (n: number) => 107 - (92 * n) / max;
  return (
    <div className="growth">
      <svg viewBox="0 0 620 135">
        {[0, 0.5, 1].map((r) => (
          <g key={r}>
            <text fill="#97a4ba" x={17} y={y(r * max) + 4}>
              {r * max}
            </text>
            <line
              x1={35}
              x2={600}
              y1={y(r * max)}
              y2={y(r * max)}
              stroke="#354053"
              strokeDasharray="3 4"
            />
          </g>
        ))}
        {rows.map((row) => (
          <text fill="#97a4ba" key={row.n} x={x(row.n)} y={128}>
            {row.n}
          </text>
        ))}
        {[0, 1].map((i) => (
          <g key={i} stroke={palette[i]}>
            <polyline
              fill="none"
              strokeDasharray={i ? "6 3" : undefined}
              strokeWidth="2.2"
              points={rows
                .map((r) => [x(r.n), y(r.values[i][metric])].join(","))
                .join(" ")}
            />
            {rows.map((r) => (
              <circle
                key={r.n}
                cx={x(r.n)}
                cy={y(r.values[i][metric])}
                r={i ? 2 : 4}
                fill={palette[i]}
              >
                <title>
                  {title(indices[i], i) +
                    "　n=" +
                    r.n +
                    "　" +
                    r.values[i][metric]}
                </title>
              </circle>
            ))}
          </g>
        ))}
      </svg>
      <table>
        <thead>
          <tr>
            <th>入力数 n</th>
            {rows.map((r) => (
              <th key={r.n}>{r.n}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {indices.map((id, i) => (
            <tr key={i} style={{ color: palette[i] }}>
              <th>{title(id, i)}</th>
              {rows.map((r) => (
                <td key={r.n}>{r.values[i][metric]}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
export function Compare({ close }: { close: () => void }) {
  const modal = useRef<HTMLDialogElement>(null),
    generation = useRef(0);
  const [indices, select] = useState([
    0,
    sorts.findIndex((s) => s.file === "quick_sort.rs"),
  ]);
  const [custom, update] = useState(() => drafts.slice());
  function change(i: number, part: Partial<Custom>) {
    dirty();
    drafts[i] = { ...custom[i], ...part };
    update(drafts.slice());
  }
  const [input, edit] = useState("5, 3, 8, 1, 2, 7, 4, 6");
  const [runs, save] = useState<Pair>();
  const [rows, plot] = useState<Growth>([]);
  const [busy, wait] = useState(false),
    [error, warn] = useState("");
  const [metric, choose] = useState<Metric>("comparisons");
  const [index, move] = useState(0),
    [playing, play] = useState(false),
    [speed, rate] = useState(1);
  const limit = runs ? Math.max(...runs.map((r) => r.points.length)) - 1 : 0;
  const [seed, setSeed] = useState("42"),
    [notice, notify] = useState("");
  async function test() {
    dirty();
    const id = ++generation.current,
      alive = () => generation.current === id;
    wait(true);
    try {
      const found = await counterexample(
        Number(seed),
        (a) =>
          alive()
            ? evaluatePair(indices, a, alive, custom)
            : Promise.resolve(undefined),
        (msg) => {
          if (alive()) notify(msg);
        },
      );
      if (!alive()) return;
      if (!found) {
        notify("20 件の入力で結果が一致しました");
        return;
      }
      edit(found.tiny.join(", "));
      save(found.last);
      move(0);
      notify(
        found.trial +
          " 件目で差を検出　[" +
          found.data.join(", ") +
          "] → " +
          found.tiny.length +
          " 要素まで縮小",
      );
    } catch (e) {
      if (alive()) {
        notify("");
        warn(String(e));
      }
    } finally {
      if (alive()) wait(false);
    }
  }
  const dirty = () => {
    notify("");
    generation.current++;
    save(undefined);
    plot([]);
    play(false);
    move(0);
    warn("");
  };
  async function run(growth = false) {
    const id = ++generation.current,
      alive = () => id === generation.current;
    wait(true);
    warn("");
    play(false);
    try {
      const data = parseData(input);
      const pair = growth
        ? runs
        : await evaluatePair(indices, data, alive, custom);
      if (!pair || !alive()) return;
      if (!growth) {
        save(pair);
        move(0);
        plot([]);
        return;
      }
      const results: Growth = [];
      for (const n of sizes(data.length)) {
        const subset =
          n === data.length
            ? pair
            : await evaluatePair(indices, data.slice(0, n), alive, custom);
        if (!subset || !alive()) return;
        results.push({ n, values: subset.map((r) => r.points.at(-1)!) });
      }
      if (alive()) plot(results);
    } catch (e) {
      if (alive()) warn(e instanceof Error ? e.message : String(e));
    } finally {
      if (alive()) wait(false);
    }
  }
  useEffect(() => {
    const dialog = modal.current!;
    dialog.showModal();
    void run();
    return () => {
      generation.current++;
      dialog.close();
    };
  }, []);
  useEffect(() => {
    if (!playing) return;
    if (index >= limit) {
      play(false);
      return;
    }
    const timer = setTimeout(() => move(index + 1), 430 / speed);
    return () => clearTimeout(timer);
  }, [playing, index, limit, speed]);
  function leave() {
    generation.current++;
    if (busy) cancel();
    close();
  }
  function seek(n: number) {
    play(false);
    move(Math.min(limit, Math.max(0, n)));
  }
  const max = Math.max(
    1,
    ...(runs?.map((r) => Math.max(...r.points.map((p) => p[metric]))) ?? []),
  );
  const displayed = metric === "depth" ? "peak" : metric;
  return (
    <dialog
      className="compare"
      ref={modal}
      onCancel={(e) => {
        e.preventDefault();
        leave();
      }}
      aria-label="アルゴリズム比較"
    >
      <div className="compare-title">
        <b>アルゴリズム比較</b>
        <span>整数配列を共通入力にして比較</span>
        <span className="spacer" />
        <button onClick={leave} title="エディタに戻る">
          <X size={18} />
          閉じる
        </button>
      </div>
      <div className="compare-data">
        <label htmlFor="numbers">入力配列</label>
        <input
          id="numbers"
          type="text"
          value={input}
          disabled={busy}
          onChange={(e) => {
            dirty();
            edit(e.target.value);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") void run();
          }}
        />
        <Generate
          disabled={busy}
          onInput={(next) => {
            dirty();
            edit(next);
          }}
        />
        <button className="run" disabled={busy} onClick={() => void run()}>
          {busy ? "計測中…" : "比較を実行"}
        </button>
      </div>
      {indices.includes(-1) && (
        <div className="compare-data">
          <label>
            テストシード{" "}
            <input
              type="text"
              style={{ width: 75 }}
              value={seed}
              disabled={busy}
              onChange={(e) => {
                setSeed(e.target.value);
                notify("");
              }}
            />
          </label>
          <button
            onClick={test}
            disabled={
              busy ||
              !seed.trim() ||
              !Number.isSafeInteger(Number(seed)) ||
              Math.abs(Number(seed)) > 2147483647
            }
          >
            自動テストと反例の縮小
          </button>
          {busy && notice && (
            <button
              onClick={() => {
                cancel();
                dirty();
                wait(false);
              }}
            >
              中断
            </button>
          )}
          <span role="status">{notice}</span>
        </div>
      )}
      {runs && indices.includes(-1) && <Difference runs={runs} seek={seek} />}
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      <div className="duo">
        {indices.map((id, i) => {
          const r = runs?.[i],
            f = r && frame(r, index);
          const desc = f?.event
            ? actions[f.event.kind] + "　" + detail(f.event)
            : "";
          return (
            <section key={i} style={{ color: palette[i] }}>
              <div className="compare-name">
                <b>{i === 0 ? "A" : "B"}</b>
                <select
                  aria-label={i ? "右のコード" : "左のコード"}
                  value={id}
                  disabled={busy}
                  onChange={(e) => {
                    dirty();
                    const next = indices.slice();
                    next[i] = Number(e.target.value);
                    select(next);
                    if (next.includes(-1)) choose("step");
                  }}
                >
                  <option value={-1}>自作コード</option>
                  {sorts.map((s, k) => (
                    <option key={k} value={k}>
                      {s.name}
                    </option>
                  ))}
                </select>
                <span className="spacer" />
                {f && (
                  <span>
                    {f.name}　{Math.min(index, r!.points.length - 1)} /{" "}
                    {r!.points.length - 1}
                  </span>
                )}
              </div>
              {id === -1 && (
                <details className="custom-code" open={!runs}>
                  <summary>コード編集 ・ {i ? "B" : "A"}</summary>
                  <fieldset disabled={busy}>
                    <button
                      onClick={() =>
                        change(i, { source: useSession.getState().source })
                      }
                    >
                      エディタからコピー
                    </button>
                    <label>
                      入力{" "}
                      <input
                        aria-label={(i ? "B" : "A") + " 入力変数"}
                        value={custom[i].input}
                        onChange={(e) => change(i, { input: e.target.value })}
                      />
                    </label>
                    <label>
                      結果{" "}
                      <input
                        aria-label={(i ? "B" : "A") + " 結果変数"}
                        placeholder="入力と同じ"
                        value={custom[i].output}
                        onChange={(e) => change(i, { output: e.target.value })}
                      />
                    </label>
                    <textarea
                      aria-label={(i ? "B" : "A") + " コード"}
                      spellCheck={false}
                      value={custom[i].source}
                      onChange={(e) => change(i, { source: e.target.value })}
                    />
                    <small>
                      main
                      直下の配列宣言に共通入力を代入します。結果は配列・数値・真偽値を指定できます。
                    </small>
                  </fieldset>
                </details>
              )}
              {r && f ? (
                <>
                  <Bars
                    data={f.data}
                    active={f.active}
                    limit={Math.max(
                      1,
                      ...r.initial.map(Math.abs),
                      ...f.data.map(Math.abs),
                    )}
                    signed={[...r.initial, ...f.data].some((n) => n < 0)}
                  />
                  <code title={f.done && r.custom ? r.result : desc}>
                    {f.done
                      ? r.custom
                        ? "結果　" + r.result
                        : "完了　[" + r.output.join(", ") + "]"
                      : desc}
                  </code>
                  <div className="compare-stats" title={metricHelp}>
                    {(Object.keys(labels) as Metric[]).map((k) => (
                      <button
                        key={k}
                        aria-pressed={metric === k}
                        onClick={() => choose(k)}
                      >
                        {labels[k]}
                        <b>{f.point[k]}</b>
                      </button>
                    ))}
                  </div>
                  <Spark
                    series={r.points.slice(0, index + 1).map((p) => p[metric])}
                    max={max}
                    limit={limit}
                    position={Math.min(index, r.points.length - 1)}
                  />
                </>
              ) : (
                <div className="empty">
                  {busy ? "実行履歴を作成中…" : "比較を実行してください"}
                </div>
              )}
            </section>
          );
        })}
      </div>
      <div className="compare-controls">
        <button title="先頭へ" disabled={!runs} onClick={() => seek(0)}>
          <RotateCcw size={16} />
        </button>
        <button
          title="前の操作"
          disabled={!index}
          onClick={() => seek(index - 1)}
        >
          <ChevronLeft size={18} />
        </button>
        <button
          className="play"
          title={playing ? "一時停止" : "同時再生"}
          disabled={!runs || busy}
          onClick={() => {
            if (index === limit) move(0);
            play(!playing);
          }}
        >
          {playing ? <Pause size={17} /> : <Play size={17} />}
        </button>
        <button
          title="次の操作"
          disabled={index >= limit}
          onClick={() => seek(index + 1)}
        >
          <ChevronRight size={18} />
        </button>
        <input
          type="range"
          aria-label="共通の操作位置"
          min={0}
          max={limit}
          disabled={!runs}
          value={index}
          onChange={(e) => seek(Number(e.target.value))}
        />
        <span>
          {index} / {limit}
        </span>
        <button disabled={!runs} onClick={() => seek(limit)}>
          末尾へ
        </button>
        <select
          aria-label="比較の再生速度"
          value={speed}
          onChange={(e) => rate(Number(e.target.value))}
        >
          {[0.5, 1, 2, 4, 8, 16].map((n) => (
            <option key={n} value={n}>
              {n}×
            </option>
          ))}
        </select>
      </div>
      <p>
        {labels[metric]}
        の推移　横軸は配列比較・交換・配列更新・呼び出し・復帰・終了を各 1
        回とした操作数です。
        {indices.includes(-1)
          ? "自作コード比較では配列の読み取りと変数の更新も含みます。"
          : ""}
        先に完了した側は停止します。
      </p>
      <div className="growth-head">
        <b>入力サイズと{labels[displayed]}</b>
        <span>配列の先頭から n 個を使った実測値</span>
        <span className="spacer" />
        <button disabled={busy || !runs} onClick={() => void run(true)}>
          サイズ別に計測
        </button>
      </div>
      {rows.length > 0 ? (
        <>
          <div className="estimates">
            {[0, 1].map((i) => (
              <b key={i} style={{ color: palette[i] }}>
                {i ? "B　" : "A　"}
                {estimate(
                  rows.map((r) => r.n),
                  rows.map((r) => r.values[i][displayed]),
                )}
              </b>
            ))}
          </div>
          <div className="estimates">
            {[0, 1].map((i) => (
              <span key={i} style={{ color: palette[i] }}>
                {i ? "B" : "A"}　時間（全履歴）{" "}
                {estimate(
                  rows.map((r) => r.n),
                  rows.map((r) => r.values[i].step),
                )}
                <br />
                空間（最大単位）{" "}
                {estimate(
                  rows.map((r) => r.n),
                  rows.map((r) => r.values[i].space),
                )}
              </span>
            ))}
          </div>
          <GrowthChart indices={indices} rows={rows} metric={displayed} />
          <p>
            時間は実行イベント数、空間は入力を含む生存変数・配列要素・呼び出し枠の合計の最大値から推定。入力の順序や長さで変化し、最悪計算量を保証しません。
          </p>
        </>
      ) : (
        <p>
          指標を選んで「サイズ別に計測」を押すと、同じ入力の長さを変えて比較します。
        </p>
      )}
    </dialog>
  );
}
