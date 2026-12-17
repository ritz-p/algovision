import { stops } from "../src/playback/focus";
import { swapPosition, drawSegment } from "../src/visualization/motion";
import { describe, expect, it, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import {
  frame,
  parseData,
  sorts,
  replay,
  program,
  sizes,
  evaluatePair,
} from "../src/comparison/runner";
import { atStep, measurements } from "../src/comparison/metrics";
import { History } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import {
  distanceSum,
  knownDistance,
  overlay,
  preview,
} from "../src/visualization/model";
import {
  layoutLinks,
  parentChange,
  treeEdge,
} from "../src/visualization/structures";
import { execute } from "../src/engine";
vi.mock("../src/engine", () => ({ execute: vi.fn() }));
function trace(code) {
  return JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: code, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 },
    ),
  );
}
function sample(id, change = (s) => s) {
  const source = change(samples.find((s) => s.file === id + ".rs").source);
  const events = trace(source);
  const h = new History(events),
    spec = infer(source, events).primary;
  function at(step) {
    const vars = h.at(step).vars;
    const data = vars.find((v) => v.name === spec?.name)?.value;
    return { info: overlay(vars, spec), data, vars };
  }
  return {
    events,
    h,
    spec,
    at,
    final: at(events.length),
    output: events.filter((e) => e.kind === "Output").map((e) => e.text),
  };
}
describe("比較と実測", () => {
  it("五つのソートで同じ負数、重複を処理し、終了後は結果を維持する", () => {
    const input = parseData("4, -2, 0, 4, 1");
    expect(sorts).toHaveLength(5);
    sorts.forEach((_, i) => {
      const r = replay(trace(program(i, input)));
      expect(r.initial).toEqual(input);
      expect(frame(r, 0).data).toEqual(input);
      expect(frame(r, 1e5)).toMatchObject({
        done: true,
        data: [-2, 0, 1, 4, 4],
      });
      for (let j = 0; j < r.points.length; j++) {
        const point = r.points[j];
        expect(atStep(r.points, point.step)).toBe(j);
        const s = r.history.at(point.step);
        expect(point).toMatchObject({
          comparisons: s.comparisons,
          swaps: s.swaps,
          depth: s.calls.length,
        });
      }
    });
  }, 60000);
  it("入力とサイズ別計測の境界", () => {
    expect(sizes(1)).toEqual([1]);
    expect(sizes(3)).toEqual([1, 2, 3]);
    expect(sizes(24)).toEqual([1, 4, 8, 12, 16, 20, 24]);
    for (const invalid of [
      "",
      "１",
      "3.2",
      "NaN",
      "10000",
      Array(25).fill(1).join(","),
    ])
      expect(() => parseData(invalid)).toThrow();
  });
  it("途中で閉じたときは次の評価を開始しない", async () => {
    let active = true;
    execute.mockImplementationOnce(async () => {
      active = false;
      return { Ok: [] };
    });
    expect(await evaluatePair([0, 1], [3, 2], () => active)).toBeUndefined();
    expect(execute).toHaveBeenCalledTimes(1);
  });
  it("実測は比較、交換、再帰呼び出しと最大深度を分離する", () => {
    expect(measurements(sample("bubble_sort").events).at(-1)).toMatchObject({
      comparisons: 10,
      swaps: 7,
      calls: 0,
    });
    expect(measurements(sample("fibonacci").events).at(-1)).toMatchObject({
      depth: 0,
      peak: 5,
      calls: 15,
    });
  });
});
describe("構造と経路の復元", () => {
  it("最大ヒープを取り出し開始時点まで復元する", () => {
    const { events, spec, at, output } = sample("heap", (s) =>
      s.replaceAll("heap", "box1"),
    );
    const heap = at(preview(events, spec)).data;
    expect(spec.mode).toBe("heap");
    expect(heap[0]).toBe(9);
    expect(heap.every((n, i) => !i || n <= heap[Math.floor((i - 1) / 2)])).toBe(
      true,
    );
    expect(output.at(-1)).toContain("[9, 8, 7, 5, 4, 3, 2, 1]");
  });
  it("統合と経路圧縮は別操作として復元する。不正な循環は追わない", () => {
    const { events, spec, at, final } = sample("union_find", (s) =>
      s.replaceAll("parent", "links"),
    );
    expect(layoutLinks([1, 0]).nodes.size).toBe(0);
    expect(layoutLinks(final.data).roots).toEqual([0]);
    const changes = events
      .filter((e) => e.kind === "ArrayWrite" && e.name === spec.name)
      .map((e) => parentChange(at(e.step).data, at(e.step - 1).data, e.index));
    expect(changes.filter((s) => s.startsWith("統合"))).toHaveLength(7);
    expect(changes.some((s) => s.includes("経路圧縮"))).toBe(true);
    expect(final.data[7]).toBe(0);
  });
  it("BST と AVL は同じ挿入・削除で同じ値を保つ", () => {
    for (const id of ["bst", "avl"]) {
      const { final, output } = sample(id);
      const tree = layoutLinks(final.data, final.info);
      const values = [...tree.nodes.values()]
        .sort((a, b) => a.column - b.column)
        .map((b) => final.data[b.id]);
      expect(values).toEqual([5, 10, 25, 28, 40, 50]);
      expect(output.some((s) => s.includes("回転"))).toBe(id === "avl");
    }
  });
  it("AVL の四方向の回転と根の削除に対応する", () => {
    for (const keys of [
      [3, 2, 1],
      [3, 1, 2],
      [1, 3, 2],
      [1, 2, 3],
    ]) {
      const { final } = sample("avl", (s) =>
        s.replace(
          /let ops = .*;/,
          "let ops = [" + keys.map((k) => "[1," + k + "]").join(",") + "];",
        ),
      );
      expect(final.data[final.info.root]).toBe(2);
      expect(layoutLinks(final.data, final.info).depth).toBe(1);
    }
    expect(
      sample("bst", (s) =>
        s.replace(/let ops = .*;/, "let ops = [[1,9],[0,9]];"),
      ).output.at(-1),
    ).toContain("[]");
  });
  it("負の距離を未到達と区別し、負閉路を検出する", () => {
    const negative = sample("bellman_ford", (s) => s.replace("0,-5", "0,-9"));
    expect(negative.final.info.distance[1]).toBe(-2);
    expect(knownDistance(negative.final.info, 1)).toBe(true);
    expect(
      sample("bellman_ford", (s) =>
        s.replace("[0, 0, 0, 3, 0, 0]", "[0, 0, 1, 3, 0, 0]"),
      ).output.at(-1),
    ).toContain("負閉路");
    expect(sample("bellman_ford").output.at(-1)).toContain("= 4");
  });
  it("プリム法で選択した 6 辺の重みが合計に一致する", () => {
    const {
      final: { data, info },
    } = sample("prim");
    const chosen = data.filter(
      (w, k) =>
        Math.floor(k / 7) < k % 7 &&
        treeEdge(Math.floor(k / 7), k % 7, info.seen, info.spanning),
    );
    expect(chosen).toHaveLength(6);
    expect(chosen.reduce((a, b) => a + b)).toBe(info.total);
    expect(info.total).toBe(14);
    expect(
      sample("prim", (s) =>
        s.replace("[0,2,4,0,0,0,0]", "[0,0,0,0,0,0,0]"),
      ).output.at(-1),
    ).toContain("非連結");
  });
  it("入次数と取り出し順を復元し、閉路を判定する", () => {
    const {
      final: { info },
    } = sample("topological");
    expect(info.order).toEqual([0, 1, 2, 3, 4, 5, 6]);
    expect(info.degree).toEqual(Array(7).fill(0));
    expect(
      sample("topological", (s) =>
        s.replace("[0,0,0,0,0,0,0]", "[1,0,0,0,0,0,0]"),
      ).output.at(-1),
    ).toContain("閉路");
  });
});
it("AVL のプレビューは回転直後の到達可能な木を表示し、削除後も平衡を保つ", () => {
  const { events, spec, at, final } = sample("avl", (source) =>
    source
      .replaceAll("keys", "values")
      .replaceAll("left", "less")
      .replaceAll("right", "more"),
  );
  const pos = preview(events, spec);
  expect(events[pos - 1].kind).toBe("Output");
  const view = at(pos);
  expect(layoutLinks(view.data, view.info).nodes.size).toBe(view.data.length);
  function height(i) {
    if (i >= final.data.length) return 0;
    const l = height(final.info.left[i]),
      r = height(final.info.right[i]);
    expect(Math.abs(l - r)).toBeLessThanOrEqual(1);
    return 1 + Math.max(l, r);
  }
  expect(height(final.info.root)).toBe(3);
});
it("全ソートを比較入力の上限で評価し、値と操作の順序を保つ", () => {
  const input = Array.from({ length: 24 }, (_, i) => 24 - i);
  for (let i = 0; i < sorts.length; i++) {
    const run = replay(trace(program(i, input)));
    expect(run.initial).toEqual(input);
    expect(run.output).toEqual(input.slice().reverse());
    expect(run.points.at(-1).step).toBe(run.history.events.length);
  }
}, 60000);
it("AVL の要点再生では再接続後の木を表示し、個別の書き込みも履歴に保持する", () => {
  const { events, spec, at } = sample("avl");
  const visible = stops(events, spec);
  const rotations = events.filter(
    (e) => e.kind === "Output" && e.text.includes("回転"),
  );
  expect(rotations.length).toBeGreaterThan(0);
  for (const rotation of rotations) {
    const links = events
      .filter(
        (e) =>
          e.step < rotation.step &&
          ((e.kind === "ArrayWrite" &&
            [spec.fields.left, spec.fields.right].includes(e.name)) ||
            (e.kind === "VariableChanged" && e.name === spec.fields.root)),
      )
      .slice(-3);
    expect(links.map((e) => visible.includes(e.step))).toEqual([
      false,
      false,
      true,
    ]);
    const tree = at(links[2].step),
      before = at(links[0].step - 1);
    expect(layoutLinks(tree.data, tree.info).nodes.size).toBe(
      layoutLinks(before.data, before.info).nodes.size,
    );
  }
});
it("交換時の軌道と経路描画は開始位置と終了位置に一致する", () => {
  expect(swapPosition(1, 1, 4, 50, 0, 12).offset).toBe(150);
  expect(swapPosition(1, 1, 4, 50, 0.5, 12).rise).toBe(12);
  expect(swapPosition(4, 1, 4, 50, 0.5, 12).rise).toBe(-12);
  expect(swapPosition(1, 1, 4, 50, 1, 12).offset).toBe(0);
  expect(drawSegment(0, 2, 0.5, false)).toBe(0);
  expect(drawSegment(1, 2, 0.5, true)).toBe(-1);
  expect(drawSegment(1, 2, 1, false)).toBe(0);
});

it("安全整数範囲外の有限距離と評価値を十進のまま表示する", () => {
  const distance = ["1152921504606846976", "-1152921504606846976"];
  expect(knownDistance({ distance, reached: [] }, 0)).toBe(true);
  expect(knownDistance({ distance, reached: [] }, 1)).toBe(false);
  expect(knownDistance({ distance, reached: [0, 1] }, 0)).toBe(false);
  expect(knownDistance({ distance, reached: [0, 1] }, 1)).toBe(true);
  expect(distanceSum(distance[0], 3)).toBe("1152921504606846979");
  expect(distanceSum(distance[0], distance[1])).toBe("0");
});
