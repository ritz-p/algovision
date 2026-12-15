import { expect, it, describe } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { jump, stops } from "../src/playback/focus";
import {
  edgesFor,
  positions,
  inPath,
  graphLayout,
  blocked,
} from "../src/visualization/graphLayout";
import {
  overlay,
  recentReads,
  preview,
  binding,
  changes,
  arrayFocus,
} from "../src/visualization/model";
function trace(name) {
  const sample = samples.find((s) => s.source.includes("@viz " + name + " "));
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: sample.source, encoding: "utf8" },
    ),
  );
  const h = new History(events),
    spec = binding(sample.source);
  return {
    h,
    events,
    spec,
    at: (n) => overlay(h.at(n).vars, spec),
    target: (n) => h.at(n).vars.find((v) => v.name === spec.name),
  };
}
describe("可視化と履歴", () => {
  it("直線上に別のノードがある場合だけ迂回する", () => {
    const points = [
      { x: 50, y: 30 },
      { x: 50, y: 110 },
      { x: 50, y: 190 },
    ];
    expect(blocked(points, 0, 2)).toBe(true);
    expect(blocked(points, 0, 1)).toBe(false);
  });
  it("検索範囲を実行履歴から復元", () => {
    const { events, at } = trace("cells data range=lo,hi");
    const e = events.find((e) => e.kind === "Comparison" && e.left);
    expect(e.left.label).toBe("mid");
    expect(at(e.step)).toMatchObject({ lo: 0, hi: 9, current: 4, target: 24 });
    expect(at(events.length)).toMatchObject({ lo: 5, hi: 7, found: 6 });
    expect(arrayFocus(undefined, "data", at(events.length), 0).outside).toBe(
      true,
    );
  }, 60000);
  it("両端の削除と要素 ID", () => {
    for (const name of ["queue", "stack"]) {
      const { events, target } = trace(name);
      const e = events.find(
        (e) =>
          e.kind === "ArrayRemove" ||
          (e.kind === "ArrayWrite" && e.value === null),
      );
      expect(changes(target(e.step), e)).toMatchObject({
        added: false,
        value: name === "queue" ? 10 : 50,
      });
      expect(target(e.step).keys).toEqual(
        name === "queue"
          ? target(e.step - 1).keys.slice(1)
          : target(e.step - 1).keys.slice(0, -1),
      );
    }
  });
  it("探索経路と辺はプログラムの変数から決まる", () => {
    const { at, events, target } = trace("graph");
    const path = at(events.length).path;
    expect(path).toEqual([6, 4, 1, 0]);
    expect(inPath(path, 1, 4)).toBe(true);
    const data = target(events.length);
    const edges = edgesFor(data.value, false, data.cols);
    expect(edges.length).toBe(7);
    const { points } = graphLayout(7, edges);
    expect(points[6].x).toBeGreaterThan(points[4].x);
    expect(points[1].x).toBe(points[2].x);
    expect(edges.every((e) => !e.directed)).toBe(true);
    expect(edgesFor([0, 3, 0, 0], false, 2)).toEqual([
      { a: 0, b: 1, weight: 3, directed: true },
    ]);
    expect(positions(7, true, 400, 240)[0].x).toBe(200);
  });
  it("迷路を巻き戻して要点再生を再開", () => {
    const { events, spec, at } = trace("maze");
    const points = stops(events, spec);
    const p = preview(events, spec);
    expect(points.length).toBeLessThan(events.length / 5);
    expect(jump(points, jump(points, p, 1), -1)).toBe(p);
    expect(at(p).path).toEqual([]);
    expect(at(events.length).path).toHaveLength(11);
    expect(at(events.length).distance[34]).toBe(10);
    expect(jump(points, 0, -1)).toBe(0);
    expect(points.at(-1)).toBe(events.length);
  });
  it("DP 表の個別セルを復元", () => {
    const { events, target } = trace("grid");
    const last = target(events.length);
    expect(last.cols).toBe(9);
    expect(last.value[44]).toBe(12);
    expect(last.previous[44]).toBe(0);
    const write = events.findLast((e) => e.kind === "ArrayWrite");
    expect([...recentReads(events, write, "dp")].sort()).toEqual([30, 35]);
  });
});
