import { diagnosis, markerMessage } from "../src/editor/diagnosis";
import { it, expect, vi } from "vitest";
import { guess, windowed } from "../src/editor/scale";
import { shrink, candidates } from "../src/editor/shrink";
import { newCase } from "../src/editor/inputLab";
import { inputGraph, neighborhood } from "../src/editor/inputGraph";
import { estimate } from "../src/comparison/estimate";
it("20万要素の末尾と横長の行列を切り出す", () => {
  const a = {
    cols: 0,
    name: "a",
    data: Array.from({ length: 200000 }, (_, i) => i),
  };
  expect(windowed(a, 0, 0).flat()).toHaveLength(120);
  expect(windowed(a, 199999, 0).flat().at(-1)).toEqual({
    index: 199999,
    value: 199999,
  });
  expect(
    windowed({ ...a, cols: 1000 }, 198, 999)
      .flat()
      .map((x) => x.index),
  ).toEqual([198999, 199999]);
  expect(windowed({ ...a, data: [] }, 0, 0)).toEqual([]);
});
it("盤面・表・隣接行列・通常行列を区別", () => {
  const a = { cols: 2, name: "a", data: [0, 3, 3, 0] };
  expect(guess(a)).toBe("隣接行列");
  expect(guess({ ...a, name: "dp" })).toBe("DP 表");
  expect(guess({ ...a, chars: true })).toBe("グリッド");
  expect(guess({ ...a, data: [0, 3, 4, 0] })).toBe("行列");
});
it("大規模グラフで端の頂点・孤立点・優先辺を表示", () => {
  const g = inputGraph(
    "2048 1999\n" +
      Array.from({ length: 1999 }, (_, i) => "1 " + (i + 2)).join("\n"),
  );
  const view = neighborhood(g, 0, 2000);
  expect(view.ids).toHaveLength(40);
  expect(view.ids).toContain(1999);
  expect(view.edges[0].line).toBe(2000);
  expect(neighborhood(g, 2047).ids).toEqual([2047]);
  expect(inputGraph("2049 1\n1 2")).toBeUndefined();
});
it("反例縮小は実行エラー・一致を除き元のケースを保つ", async () => {
  const item = newCase(1, "5\n1 2 3 4 5\n");
  const run = async (code, input) => {
    const xs = input.trim().split(/\s+/).map(Number);
    expect(xs[0]).toBe(xs.length - 1);
    if (xs.length < 3) return { Err: { line: 1, message: "too short" } };
    return {
      Ok: [
        {
          kind: "Output",
          text: code === "wrong" && xs.slice(1).includes(4) ? "1" : "0",
        },
      ],
    };
  };
  const reduced = await shrink(
    "wrong",
    item,
    { reference: "right" },
    () => true,
    vi.fn(),
    run,
  );
  expect(reduced.answer.status).toBe("WA");
  expect(reduced.item.stdin).toMatch(/^2\n/);
  expect(item.stdin).toBe("5\n1 2 3 4 5\n");
  expect(
    await shrink(
      "wrong",
      item,
      { reference: "right" },
      () => false,
      vi.fn(),
      run,
    ),
  ).toBeUndefined();
  expect([...candidates("4 3\n1 2\n2 3\n3 4\n")][0]).toBe("4 1\n3 4\n");
});
it("計測点不足を示し、実測値を複数のモデルから推定する", () => {
  const ns = [1, 2, 4, 8, 16, 32];
  for (const [label, f] of [
    ["n", (x) => x],
    ["n log n", (x) => x * Math.log2(x)],
    ["n²", (x) => x * x],
  ]) {
    expect(
      estimate(
        ns,
        ns.map((x) => 5 + 2 * f(x)),
      ),
    ).toContain("O(" + label + ")");
  }
  expect(estimate([1, 2], [1, 2])).toBe("測定点不足");
});

it("keeps windowed rows inside the selected 3D plane", () => {
  const a = {
    name: "dp",
    cols: 4,
    plane_rows: 3,
    data: Array.from({ length: 24 }, (_, i) => i),
  };
  expect(windowed(a, 0, 0).flat().at(-1).index).toBe(11);
  expect(windowed(a, 2, 3, 1)).toEqual([[{ index: 23, value: 23 }]]);
  expect(diagnosis("配列は合計 8,192 要素までです").large).toBe(true);
  expect(diagnosis("添字が不正です").help).toContain("a.len()");
  expect(diagnosis("UTF-8 の境界").help).toContain("chars()");
});

it("matches plain decimal input limits before generic input advice", () => {
  for (const message of [
    "配列の長さは 8192 以内にしてください",
    "標準入力は配列ごとに 8192 要素までです",
  ]) {
    expect(diagnosis(message).large).toBe(true);
  }
});

it("diagnostic markers distinguish element types from storage limits", () => {
  expect(markerMessage("未対応の要素型")).toContain("rows.push");
  expect(diagnosis("未対応の要素型").large).toBe(false);
  expect(markerMessage("配列は合計 8,192 要素までです")).toContain("250万");
});

it("可変長の行をまたがず空行とセルの添字を維持する", () => {
  const a = {
    name: "rows",
    cols: 0,
    row_offsets: [0, 0, 2, 3, 6],
    data: [1, 2, 3, 4, 5, 6],
  };
  expect(guess(a)).toBe("可変長配列");
  expect(windowed(a, 0, 0).map((cells) => cells.map((c) => c.value))).toEqual([
    [],
    [1, 2],
    [3],
    [4, 5, 6],
  ]);
  expect(windowed(a, 1, 1).map((cells) => cells.map((c) => c.index))).toEqual([
    [1],
    [],
    [4, 5],
  ]);
  expect(windowed({ ...a, row_offsets: [0], data: [] }, 0, 0)).toEqual([]);
});
