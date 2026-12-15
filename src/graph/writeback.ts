import { literal } from "../editor/literals";
import type { Binding } from "../visualization/model";
import { type Graph } from "./search";
export function rewrite(
  source: string,
  binding: Binding | undefined,
  g: Graph,
) {
  if (binding?.mode !== "graph")
    throw Error("通常画面でグラフのコードを解析してから開いてください");
  const target = literal(source, binding.name, true);
  const n = g.points.length;
  let rows = g.points.map((_, i) => g.weights.slice(i * n, (i + 1) * n));
  if (binding.fields.neighbors === "true") {
    if (g.weights.some((w) => w > 1))
      throw Error("隣接リストは重み 1 のみ反映できます");
    const width =
      target.raw.match(/\[[\s\d,\-]+\]/)?.[0].match(/-?\d+/g)?.length ?? 0;
    rows = rows.map((row) => {
      const ids = row.flatMap((w, i) => (w ? [i] : []));
      if (ids.length > width) throw Error("元の隣接リストの列数を超えています");
      return ids.concat(Array(width - ids.length).fill(-1));
    });
  }
  const next =
    "[\n" +
    rows.map((row) => "        [" + row.join(", ") + "],").join("\n") +
    "\n    ]";
  return {
    source: target.replace(next),
    old: target.raw,
    next,
    name: binding.name,
  };
}
