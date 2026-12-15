import { expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { overlay, arrayFocus } from "../src/visualization/model";
import { matrixFrom } from "../src/visualization/adjacency";
function execute(source) {
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: source, encoding: "utf8" },
    ),
  );
  const h = new History(events),
    views = infer(source, events);
  return {
    events,
    views,
    at: (step) => overlay(h.at(step).vars, views.primary),
  };
}
it("閉区間の二分探索で右端を含み、-1 を一致と扱わない", () => {
  const { views, at, events } = execute(`fn main(){
 let nums=[2,4,6,8];let needle=8;let mut a=0;let mut b=nums.len()-1;let mut pos=-1;
 while a<=b && pos==-1 {let center=(b+a)/2;if nums[center]==needle{pos=center;}else if nums[center]<needle{a=center+1;}else{b=center-1;}}
 }`);
  expect(views.primary.fields).toMatchObject({
    range: "a,b",
    inclusive: "true",
    found: "pos",
  });
  const info = at(events.find((e) => e.name === "center").step);
  expect(arrayFocus(undefined, "nums", info, 3)).toMatchObject({
    outside: false,
    hit: false,
  });
  expect(at(events.length).found).toBe(3);
});
it("隣接リストと添字式のキューの識別、巻き戻し", () => {
  const source = samples
    .find((s) => s.file === "neighbors.rs")
    .source.replaceAll("todo", "waiting")
    .replaceAll("first", "cursor")
    .replace("cursor += 1", "cursor = cursor + 1");
  const { views, events, at } = execute(source);
  expect(views.primary.fields).toMatchObject({
    neighbors: "true",
    head: "cursor",
    frontier: "waiting",
  });
  expect(views.byName.get("waiting").mode).toBe("queue");
  expect(at(events.length)).toMatchObject({
    order: [0, 1, 2, 3, 4, 5],
    frontier: [],
  });
  expect(
    at(events.find((e) => e.name === "cursor" && e.value === 2).step).frontier,
  ).toEqual([2]);
  expect(matrixFrom([1, -1, -1, -1], 2, true)).toEqual([0, 1, 0, 0]);
  expect(matrixFrom([2, -1, -1, -1], 2, true)).toBeUndefined();
});
it("順次参照だけの配列や範囲外の頂点を含む表は探索と断定しない", () => {
  const { views } = execute(
    "fn main(){let mut a=vec![1,2];let mut i=0;while i<a.len(){let x=a[i];i+=1;} }",
  );
  expect(views.primary?.mode).not.toBe("queue");
  const invalid = samples
    .find((s) => s.file === "neighbors.rs")
    .source.replaceAll("-1", "-2");
  expect(execute(invalid).views.primary?.mode).not.toBe("graph");
});
