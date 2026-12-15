import { literal } from "../editor/literals";
import { samples } from "../samples";
import type { Graph } from "./search";
import { History } from "../playback/history";
import type { Event } from "../playback/types";
import { infer } from "../visualization/infer";
import { overlay } from "../visualization/model";

export const solvers = ["ford", "dinic"];
export type Input = Pick<Graph, "weights" | "start" | "goal">;
function program(id: string) {
  return literal(
    samples.find((s) => s.file === id + ".rs")!.source,
    "capacity",
    true,
  );
}
export function exampleCapacity(): Input {
  const rows: number[][] = JSON.parse(
    program("ford").raw.replace(/,\s*\]/g, "]"),
  );
  return { weights: rows.flat(), start: 0, goal: rows.length - 1 };
}
export function flowSource(id: string, g: Input) {
  const n = Math.sqrt(g.weights.length);
  if (n < 2 || g.start === g.goal)
    throw Error("始点と終点には異なる頂点を選んでください");
  if (
    !Number.isInteger(n) ||
    ![g.start, g.goal].every((i) => Number.isInteger(i) && i >= 0 && i < n) ||
    g.weights.some((x) => !Number.isSafeInteger(x) || x < 0)
  )
    throw Error("容量と頂点の指定を確認してください");
  const rows = Array.from({ length: n }, (_, i) =>
    g.weights.slice(n * i, n * (i + 1)),
  );
  // The two editable examples share the same source/sink convention.
  return program(id)
    .replace(JSON.stringify(rows))
    .replace("let sink = n - 1;", "let sink = " + g.goal + ";")
    .replaceAll("vec![0];", "vec![" + g.start + "];")
    .replace("used[0] = 1;", "used[" + g.start + "] = 1;")
    .replace("level[0] = 0;", "level[" + g.start + "] = 0;");
}
export function augmentations(source: string, events: Event[]) {
  const h = new History(events),
    spec = infer(source, events).primary;
  if (!spec?.fields.residual) throw Error("残余容量の対応を取得できません");
  const points = events.filter(
    (e) =>
      (e.kind === "VariableChanged" && e.name === spec.fields.total) ||
      (e.kind === "VariableDeclared" && e.name === spec.fields.total),
  );
  if (!points.length) throw Error("流量の記録がありません");
  return points.map((e) => overlay(h.at(e.step).vars, spec));
}
