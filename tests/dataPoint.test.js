import { describe, it, expect } from "vitest";
import { History } from "../src/playback/history";
import {
  changes,
  parseCell,
  resume,
  remember,
} from "../src/playback/dataPoint";
import {
  entries,
  neighbors,
  scalarCollection,
} from "../src/visualization/CollectionView";
function trace(items) {
  return items.map((e, i) => ({
    scope: 1,
    line: 1,
    step: i + 1,
    name: "a",
    ...e,
  }));
}
describe("データブレークポイント", () => {
  it("同値の書き込みは飛ばし交換・削除・再追加を検出する", () => {
    const h = new History(
      trace([
        { kind: "ArrayCreated", value: [2, 3] },
        { kind: "ArrayWrite", index: 1, value: 3 },
        { kind: "ArraySwap", left: 0, right: 1 },
        { kind: "ArrayRemove", index: 1, value: 2 },
        { kind: "ArrayWrite", index: 1, value: 5 },
      ]),
    );
    expect(changes(h, parseCell("a[1]"))).toEqual([3, 4, 5]);
    for (const s of ["a", "a[-1]", "a[i]", "a[0] + 1", "a[3][5][2]"])
      expect(parseCell(s)).toBeUndefined();
  });
  it("前の行が伸びても論理的な添字を維持する", () => {
    const h = new History(
      trace([
        {
          kind: "ArrayCreated",
          value: [2, 3],
          hint: { fields: { kind: "Vec<Vec<int>>", labels: "0,1,2" } },
        },
        { kind: "VariableChanged", value: [2, 8, 3], row_offsets: [0, 2, 3] },
        { kind: "ArrayWrite", index: 2, value: 4 },
      ]),
    );
    expect(changes(h, parseCell("a[1][0]"))).toEqual([3]);
    expect(changes(h, parseCell("a[0][1]"))).toEqual([2]);
  });
  it("行が移動しても同じ反復に戻り、反復が減ったら最後に戻る", () => {
    const ev = trace(
      Array.from({ length: 3 }, () => ({ kind: "LineExecuted", line: 2 })),
    );
    const a = remember("loop{\n x+=1;", ev, 2);
    const next = ev.map((e) => ({ ...e, line: 3 }));
    expect(resume(a, "\nloop{\n x+=1;", next)).toBe(2);
    expect(resume(a, "\nloop{\n x+=1;", next.slice(0, 1))).toBe(1);
  });
  it("マップはキーで差分を取り、重みを頂点と区別する", () => {
    expect(
      entries([1, 8, 3, 6], true, [2, 2, 3, 5]).map(([k, v]) => [k, v.change]),
    ).toEqual([
      [1, "追加"],
      [3, "更新"],
      [2, "削除"],
    ]);
    expect(entries([3, 2], false, [2, 3]).every(([, v]) => !v.change)).toBe(
      true,
    );
    expect(neighbors([1, 2, 2, 1, 0, 3], [0, 2, 4, 6], 1, 2)).toEqual({
      incoming: [0],
      outgoing: [2],
    });
  });
});

it("タプル集合を整数集合の表示に変換しない", () => {
  expect(scalarCollection("BTreeSet", "BTreeSet<(int,int)>")).toBe(false);
  expect(scalarCollection("BTreeSet", "BTreeSet")).toBe(true);
});
it("同じ配列が多数回更新されても変更元と変更先を区別する", () => {
  const events = trace([
    { kind: "ArrayCreated", value: Array(20000).fill(0) },
    ...Array.from({ length: 2000 }, (_, i) => ({
      kind: "ArrayWrite",
      index: i % 2,
      value: i,
    })),
  ]);
  expect(changes({ events }, parseCell("a[1]"))).toHaveLength(1000);
  expect(events[0].value[1]).toBe(0);
});
