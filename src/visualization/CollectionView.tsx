import { useState } from "react";
import { highlights, type ViewProps } from "./model";
export function entries(values: number[], map: boolean, previous?: number[]) {
  const rows = new Map<
    number,
    { index: number; value?: number; before?: number; change?: string }
  >();
  for (let i = 0; i < values.length; i += map ? 2 : 1)
    rows.set(values[i], {
      index: i,
      value: map ? values[i + 1] : undefined,
      change: previous ? "追加" : undefined,
    });
  if (previous)
    for (let i = 0; i < previous.length; i += map ? 2 : 1) {
      const key = previous[i],
        row = rows.get(key),
        before = map ? previous[i + 1] : undefined;
      if (!row) rows.set(key, { index: -1, value: before, change: "削除" });
      else {
        row.change = row.value !== before ? "更新" : undefined;
        row.before = before;
      }
    }
  return [...rows];
}
export function scalarCollection(kind: string | undefined, type: string) {
  return (
    !type.includes("<") &&
    ["HashSet", "BTreeSet", "HashMap", "BTreeMap"].includes(kind || type)
  );
}
export function CollectionView({
  v,
  info,
  event,
  inspect,
}: ViewProps & { inspect: (index: number) => void }) {
  const [query, set] = useState("");
  const kind = info.kind || v.type;
  const map = kind.endsWith("Map"),
    hot = highlights(event, v.name);
  const previous =
    event?.step === v.changed && Array.isArray(v.previous)
      ? v.previous
      : undefined;
  const all = entries(v.value, map, previous);
  const rows = all.filter(([key]) => String(key).includes(query.trim()));
  const n = v.value.length / (map ? 2 : 1);
  return (
    <div className="extra-rows collection-view">
      <label>
        <strong>
          {kind}　{n} 件
        </strong>
        <input
          aria-label={map ? "キーの検索" : "集合の検索"}
          placeholder={map ? "キーで絞り込み" : "要素で絞り込み"}
          value={query}
          onChange={(e) => set(e.target.value)}
        />
      </label>
      <div className="fields" aria-live="polite">
        {!rows.length && (
          <span className="muted">{n ? "一致なし" : "空です"}</span>
        )}
        {rows.map(([key, { index, value, before, change }]) => (
          <button
            type="button"
            key={key}
            disabled={index < 0}
            data-watch={index < 0 ? undefined : index + (map ? 1 : 0)}
            onClick={() => inspect(index + (map ? 1 : 0))}
            title={index >= 0 ? "更新・読み取り履歴を表示" : undefined}
            className={
              change === "削除"
                ? "removed"
                : change ||
                    hot.includes(index) ||
                    (map && hot.includes(index + 1))
                  ? "hot"
                  : ""
            }
          >
            {map && <small>key {key}</small>}
            <b>
              {change === "更新" && <small>{before} → </small>}
              {map ? value : key}
            </b>
            {change && <small>{change}</small>}
          </button>
        ))}
      </div>
    </div>
  );
}
export function neighbors(
  values: number[],
  offsets: number[],
  vertex: number,
  width: number,
) {
  const incoming: number[] = [],
    outgoing: number[] = [];
  for (let row = 0; row + 1 < offsets.length; row++) {
    for (let i = offsets[row]; i < offsets[row + 1]; i += width) {
      if (values[i] === vertex) incoming.push(row);
      if (row === vertex) outgoing.push(values[i]);
    }
  }
  return { incoming, outgoing };
}
