import { expect, it } from "vitest";
import { History, apply, initial } from "../src/playback/history";
import { gridWindow } from "../src/visualization/window";
it("大きな行列でも表示範囲だけを生成し、元の添字を維持する", () => {
  const page = gridWindow(8192, 1024, 8191);
  expect(page.indices.at(-1)).toBe(8191);
  expect(page.indices).toHaveLength(32);
  expect(gridWindow(8100, 90, 4123).indices).toContain(4123);
  expect(gridWindow(8100, 90, 4123).indices.length).toBeLessThanOrEqual(320);
  expect(gridWindow(8192, 1024, 0, true).indices).toHaveLength(8192);
  expect(gridWindow(101, 12, 0).indices).toHaveLength(101);
});
it("交互の書き込み・交換・追記と巻き戻しで過去の状態が変わらない", () => {
  const events = [];
  const push = (e) =>
    events.push({ scope: 0, step: events.length + 1, line: 1, ...e });
  for (const name of ["a", "b"])
    push({
      kind: "ArrayCreated",
      name,
      value: Array(2048).fill(0),
      fixed: false,
    });
  for (let i = 0; i < 2500; i++) {
    push({
      kind: "ArrayWrite",
      name: i % 2 ? "b" : "a",
      index: i % 2048,
      value: i + 1,
    });
    if (i === 100) push({ kind: "ArraySwap", name: "a", left: 0, right: 1 });
    if (i === 200)
      push({ kind: "ArrayWrite", name: "b", index: 2048, value: 99 });
  }
  const history = new History(events);
  const old = history.at(10);
  for (const step of [
    1100,
    103,
    2048,
    events.length,
    16,
    12,
    0,
    events.length,
  ]) {
    const state = initial();
    for (const e of events.slice(0, step)) apply(state, e);
    expect(history.at(step)).toEqual(state);
  }
  expect(old.vars[0].value[0]).toBe(1);
  expect(old.vars[0].value[100]).toBe(0);
  const keys = history.at(events.length).vars[1].keys;
  expect(new Set(keys).size).toBe(keys.length);
  expect(history.checkpointCount).toBeLessThanOrEqual(16);
});
