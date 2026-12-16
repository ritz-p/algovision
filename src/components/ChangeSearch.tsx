import { useState, useMemo } from "react";
import { useSession } from "../store";
import { MapDialog, TraceControls } from "./TraceMaps";
import { changes, searchChanges, target, heatCounts } from "../editor/changes";
import { latest } from "../editor/traceMaps";
import "./debugLab.css";

export function ChangeSearch({ close }: { close: () => void }) {
  const { history, step, seek, source } = useSession();
  const [query, type] = useState(""),
    [count, toggle] = useState(false),
    [selected, pick] = useState<number>();
  const entries = useMemo(() => changes(history.events), [history]);
  const tables = useMemo(
    () => entries.filter((e) => e.binding.cols && e.step === e.binding.start),
    [entries],
  );
  const hits = useMemo(() => searchChanges(entries, query), [entries, query]);
  const current = latest(hits, step);
  const start = Math.max(0, hits.indexOf(current!) - 3);
  const match = tables.find(
    (t) => t.binding.name === query.split("[")[0],
  )?.step;
  const b = (tables.find((t) => t.step === (selected ?? match)) ?? tables[0])
    ?.binding;
  const vars = history.at(step).vars;
  const variable =
    b && step >= b.start
      ? vars.findLast((v) => v.name === b.name && v.scope === b.scope)
      : undefined;
  const replaced =
    b &&
    entries.some(
      (e) =>
        e.step > b.start &&
        e.step <= step &&
        e.binding.start === e.step &&
        e.binding.name === b.name &&
        e.binding.scope === b.scope,
    );
  const data =
    Array.isArray(variable?.value) && !replaced ? variable.value : [];
  const numbers = b && count ? heatCounts(entries, b, data.length, step) : data;
  const min = count ? 0 : Math.min(...numbers),
    max = Math.max(...numbers);
  const lines = source.split("\n");
  return (
    <MapDialog title="変更検索" close={close}>
      <div className="map-note debug-search">
        <input
          aria-label="変数・添字"
          placeholder="変数名、a[2]、dp[3][5]"
          value={query}
          onChange={(e) => {
            type(e.target.value);
            pick(undefined);
          }}
        />
        <b>{hits.length} 件</b>{" "}
        クリックで該当行へ移動。添字指定では要素への書き込み・交換・削除を検索します。
      </div>
      <TraceControls points={hits} />
      <div className="debug-log">
        {hits
          .slice(start, start + 12)
          .map(({ step: s, binding, indices, text }, i) => {
            const e = history.events[s - 1];
            return (
              <button
                key={s + "-" + i}
                aria-pressed={step === s}
                onClick={() => seek(s)}
              >
                <span>
                  #{s}　{e.line} 行
                </span>
                <b>
                  {indices
                    ?.map((j) => target(binding.name, binding.cols, j))
                    .join(" ↔ ") ?? binding.name}{" "}
                  {text}
                </b>
                <code>{e.flow?.expression || lines[e.line - 1]?.trim()}</code>
              </button>
            );
          })}
      </div>
      {b && (
        <>
          <div className="graph-config">
            <select
              aria-label="ヒートマップの配列"
              value={b.start}
              onChange={(e) => {
                pick(+e.target.value);
                seek(+e.target.value);
              }}
            >
              {tables.map((t) => (
                <option key={t.step} value={t.step}>
                  {t.binding.name} ・ #{t.step}
                </option>
              ))}
            </select>
            <button aria-pressed={!count} onClick={() => toggle(false)}>
              値
            </button>
            <button aria-pressed={count} onClick={() => toggle(true)}>
              更新頻度
            </button>
            {numbers.length > 0 ? (
              <span>
                小 {min}　<span className="heat-ramp" />　{max} 大
              </span>
            ) : (
              <button onClick={() => seek(b.start)}>配列の作成へ</button>
            )}
          </div>
          <div className="map-scroll heat-scroll">
            <div
              className="trace-board"
              style={{
                gridTemplateColumns: "repeat(" + b.cols + ",minmax(54px,auto))",
              }}
            >
              {numbers.map((v, i) => {
                const name = target(b.name, b.cols, i),
                  intensity = max === min ? 0 : (v - min) / (max - min);
                return (
                  <button
                    key={i}
                    aria-label={name}
                    title={name + " = " + v}
                    style={{
                      background:
                        "hsl(" +
                        (216 - intensity * 52) +
                        " 55% " +
                        (15 + intensity * 22) +
                        "%)",
                    }}
                    onClick={() => {
                      type(name);
                      const a = searchChanges(entries, name).filter(
                        (x) => x.binding === b,
                      );
                      const hit = a.find((x) => x.step > step) ?? a[0];
                      if (hit) seek(hit.step);
                    }}
                  >
                    <small>
                      [{Math.floor(i / b.cols)}][{i % b.cols}]
                    </small>
                    {v}
                  </button>
                );
              })}
            </div>
          </div>
        </>
      )}
    </MapDialog>
  );
}
