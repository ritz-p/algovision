import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useSession } from "../store";
import { latest, gridSteps, dpRoute, type Table } from "../editor/traceMaps";
import "./traceMaps.css";

export function TraceControls({
  points,
  children,
}: {
  points: { step: number }[];
  children?: ReactNode;
}) {
  const { step, seek, history } = useSession();
  const [play, toggle] = useState(false);
  const current = latest(points, step);
  const i = current ? points.indexOf(current) : -1;
  const next = points[i + 1],
    prev = points[current?.step === step ? i - 1 : i];
  function go(s: number) {
    toggle(false);
    seek(s);
  }
  useEffect(() => {
    if (!play) return;
    if (!next) {
      toggle(false);
      return;
    }
    const timer = setTimeout(() => seek(next.step), 520);
    return () => clearTimeout(timer);
  }, [next, play, seek]);
  return (
    <div className="trace-controls">
      <button
        disabled={!prev}
        aria-label="前の変化"
        onClick={() => prev && go(prev.step)}
      >
        ◀
      </button>
      <button
        disabled={!points.length}
        onClick={() => {
          if (!play && !next) seek(0);
          toggle(!play);
        }}
      >
        {play ? "停止" : "変化を再生"}
      </button>
      <button
        disabled={!next}
        aria-label="次の変化"
        onClick={() => next && go(next.step)}
      >
        ▶
      </button>
      <input
        type="range"
        aria-label="履歴の位置"
        min={0}
        max={history.events.length}
        value={step}
        onChange={(e) => go(+e.target.value)}
      />
      <span>
        #{step} ・ {history.events[step - 1]?.line ?? "–"} 行目
      </span>
      {children}
      {!points.length && <small>対応する操作が履歴にありません</small>}
    </div>
  );
}
export function MapDialog({
  title,
  close,
  children,
}: {
  title: string;
  close: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    d.showModal();
    return () => d.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className="stdin-graph"
      aria-label={title}
      onCancel={close}
    >
      <div className="case-top">
        <strong>{title}</strong>
        <button onClick={close}>閉じる ×</button>
      </div>
      {children}
    </dialog>
  );
}
function useCellSteps<T extends { step: number; index: number }>(points: T[]) {
  return useMemo(() => {
    const cells = new Map<number, T[]>();
    for (const p of points) {
      if (!cells.has(p.index)) cells.set(p.index, []);
      cells.get(p.index)!.push(p);
    }
    return cells;
  }, [points]);
}
export function BoardPreview({
  rows,
  close,
}: {
  rows: string[][];
  close: () => void;
}) {
  const { history, step, seek } = useSession(),
    width = rows[0].length;
  const points = useMemo(
    () => gridSteps(history.events, rows),
    [history, rows],
  );
  const cell = latest(points, step);
  const visits = useCellSteps(points);
  return (
    <MapDialog
      title={"入力の盤面　" + rows.length + " × " + width}
      close={close}
    >
      <TraceControls points={points}>
        {cell && (
          <b>
            現在 [{Math.floor(cell.index / width)}][{cell.index % width}]
          </b>
        )}
      </TraceControls>
      <div className="map-scroll">
        <div
          className="trace-board"
          style={{ gridTemplateColumns: "repeat(" + width + ", 38px)" }}
        >
          {rows.flat().map((c, i) => {
            const hits = visits.get(i) ?? [],
              next = hits.find((p) => p.step > step) ?? hits[0];
            return (
              <button
                key={i}
                data-tile={c}
                aria-pressed={cell?.index === i}
                title={
                  "[" +
                  Math.floor(i / width) +
                  "][" +
                  (i % width) +
                  "] ・ " +
                  hits.length +
                  " 回"
                }
                onClick={() => next && seek(next.step)}
              >
                {c}
              </button>
            );
          })}
        </div>
      </div>
      <div className="map-note">
        # 壁　 S 始点　 G 終点　・　マスを選択すると次の読み書きへ移動
      </div>
    </MapDialog>
  );
}
export function TablePreview({
  tables,
  close,
}: {
  tables: Table[];
  close: () => void;
}) {
  const { history, step, seek } = useSession();
  const [id, pick] = useState(0),
    table = tables[id],
    cols = table.cols;
  const change = latest(table.changes, step);
  const path = useMemo(
    () => dpRoute(history.events, table, change),
    [history, table, change],
  );
  const route = new Set(path);
  const chosen = change?.sources.find((s) => s.step === change.chosen);
  const updates = useCellSteps(table.changes);
  const vars = history.at(step).vars;
  const variable = vars.findLast(
    (v) => v.name === table.name && v.scope === table.scope,
  );
  const data = variable?.value;
  const at = (i: number) =>
    cols ? "[" + Math.floor(i / cols) + "][" + (i % cols) + "]" : "[" + i + "]";
  return (
    <MapDialog title="DP 遷移の推定" close={close}>
      <TraceControls points={table.changes}>
        <select
          aria-label="DP 配列"
          value={id}
          onChange={(e) => {
            const i = +e.target.value;
            pick(i);
            seek(tables[i].changes[0].step);
          }}
        >
          {tables.map((t, i) => (
            <option key={t.created} value={i}>
              {t.name} ・ 宣言 #{t.created} ・ {t.changes.length} 更新
            </option>
          ))}
        </select>
      </TraceControls>
      <div className="map-note">
        同じ配列の計算結果を別の要素で再利用した履歴から推定 ・{" "}
        <b>水色が遷移元</b> ／ <em>黄色が更新先</em>
        {chosen && <span>紫が採用経路</span>}
      </div>
      {change && (
        <div className="map-note dp-formula">
          <code>
            {table.name}
            {at(change.index)} = {change.formula || "式を取得できません"}
          </code>
          {chosen ? (
            <span>採用経路　{path.map(at).join(" → ")}</span>
          ) : (
            <small>採用元を一つに特定できません</small>
          )}
          {change.explanation && (
            <small className="dp-reason">{change.explanation}</small>
          )}
        </div>
      )}
      <div className="map-scroll">
        {Array.isArray(data) &&
        step >= table.created &&
        step < (table.replaced ?? Infinity) ? (
          <div
            className="trace-board"
            style={{
              gridTemplateColumns:
                "repeat(" +
                (cols || Math.min(12, data.length)) +
                ", minmax(62px,auto))",
            }}
          >
            {data.map((x, i) => {
              const hits = updates.get(i) ?? [];
              return (
                <button
                  key={i}
                  data-origin={change?.sources.some((r) => r.index === i)}
                  data-route={route.has(i) && !!chosen}
                  aria-pressed={change?.index === i}
                  onClick={() => {
                    const hit = hits.find((c) => c.step > step) ?? hits[0];
                    if (hit) seek(hit.step);
                  }}
                >
                  <small>{at(i)}</small>
                  {x}
                </button>
              );
            })}
          </div>
        ) : (
          <button onClick={() => seek(table.changes[0].step)}>
            最初の更新へ
          </button>
        )}
      </div>
      <div className="map-note">
        {change ? (
          <>
            {" "}
            {change.sources.map((r) => (
              <button key={r.step} onClick={() => seek(r.step)}>
                {r.step === change.chosen ? "採用 " : ""}
                {table.name}
                {at(r.index)} = {r.value}
              </button>
            ))}{" "}
            →{" "}
            <button onClick={() => seek(change.step)}>
              {table.name}
              {at(change.index)} ・ #{change.step}
            </button>
          </>
        ) : (
          "次の変化で計算に使った値を表示します"
        )}
      </div>
    </MapDialog>
  );
}
