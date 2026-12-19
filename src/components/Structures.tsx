import { heapPair } from "../playback/types";
import { useMemo, useState } from "react";
import { useSession } from "../store";
import { MapDialog, TraceControls } from "./TraceMaps";
import { inspect, type Structure } from "../editor/structures";
export function Structures({
  items,
  close,
}: {
  items: Structure[];
  close: () => void;
}) {
  const { step, seek } = useSession();
  const [id, select] = useState(0);
  const s = items[id] ?? items[0];
  const { data, current, ranges, message, groups } = useMemo(
    () => inspect(s, step),
    [s, step],
  );
  const heap = s.kind === "最小ヒープ";
  const activeIndices =
    current && "value" in current && current.value === null
      ? []
      : [current?.index, current?.swapWith];
  const rangesAtStep = activeIndices.flatMap((i) =>
    i !== undefined && ranges[i] ? ["[" + ranges[i]!.join(", ") + ")"] : [],
  );
  const points = s.points;
  const jumps = useMemo(() => {
    const first = new Map<number, number>(),
      next = new Map<number, number>();
    for (const p of points) {
      for (const index of [p.index, p.swapWith]) {
        if (index === undefined) continue;
        if (!first.has(index)) first.set(index, p.step);
        if (p.step > step && !next.has(index)) next.set(index, p.step);
      }
    }
    return (i: number) => next.get(i) ?? first.get(i);
  }, [step, points]);
  return (
    <MapDialog title="データ構造の操作（推定）" close={close}>
      <TraceControls points={points}>
        <select
          aria-label="構造の選択"
          value={id}
          onChange={(e) => {
            select(+e.target.value);
            seek(items[+e.target.value].points[0].step);
          }}
        >
          {items.map((v, i) => (
            <option key={v.start} value={i}>
              {v.kind} · {v.name} #{v.start}
            </option>
          ))}
        </select>
      </TraceControls>
      <div className="map-note">
        {step < s.start ? (
          <button onClick={() => seek(points[0].step)}>最初の操作へ</button>
        ) : (
          <b>{message}</b>
        )}
        {!!rangesAtStep.length && <em> 担当区間 {rangesAtStep.join(" ↔ ")}</em>}
        {heap
          ? s.charKeys
            ? "　（文字, 整数）をヒープ順に表示"
            : "　（距離, 頂点）をヒープ順に表示"
          : s.kind === "Union-Find"
            ? "　添字 → 親"
            : "　担当区間は 0 始まりの半開区間。ノードを選ぶと次の参照・更新に移動します。"}
      </div>
      {step >= s.start && (
        <div className="structure-body">
          {!!groups.size && (
            <div className="sets">
              {[...groups].map(([r, a]) => (
                <span key={r}>
                  根 {r}　{a.join(" · ")}
                </span>
              ))}
            </div>
          )}
          <div className="structure-grid">
            {data.map((value, i) => {
              if (heap && i % 2) return null;
              const k = heap ? i / 2 : i;
              const next = jumps(heap ? 0 : k);
              return (
                <button
                  key={i}
                  data-hot={activeIndices.includes(k)}
                  disabled={!next}
                  onClick={() => next && seek(next)}
                >
                  <small>
                    #{k} {ranges[i] ? "[" + ranges[i]!.join(", ") + ")" : ""}
                  </small>
                  <strong>
                    {heap
                      ? heapPair(data, i, s.charKeys)
                      : s.kind === "Union-Find"
                        ? value < 0
                          ? "根 · " + -value + " 個"
                          : i + " → " + value
                        : value}
                  </strong>
                </button>
              );
            })}
          </div>
        </div>
      )}
      <div className="structure-history">
        {points
          .slice(
            Math.max(0, points.indexOf(current!) - 3),
            Math.max(0, points.indexOf(current!) - 3) + 8,
          )
          .map((p) => (
            <button
              key={p.step}
              onClick={() => seek(p.step)}
              aria-pressed={p === current}
            >
              #{p.step}　
              {p.replacement
                ? "全体を更新"
                : p.swapWith !== undefined
                  ? "交換 [" + p.index + "] ↔ [" + p.swapWith + "]"
                  : p.value === null
                    ? "削除 [" + p.index + "]"
                    : heap
                      ? p.value + " 組"
                      : (p.write ? "更新" : "参照") + " [" + p.index + "]"}
            </button>
          ))}
      </div>
    </MapDialog>
  );
}
