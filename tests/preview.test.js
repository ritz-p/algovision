import { it, expect, vi, afterEach, beforeEach } from "vitest";
import { execute, cancel } from "../src/engine";
vi.mock("../src/engine", () => ({ execute: vi.fn(), cancel: vi.fn() }));
let session;
beforeEach(async () => {
  vi.useFakeTimers();
  vi.stubGlobal("localStorage", {});
  vi.resetModules();
  session = (await import("../src/store")).useSession.getState;
  execute.mockResolvedValue({ Ok: [] });
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});
it("最後の編集から750ms後に1度だけプレビューする", async () => {
  session().edit("a");
  await vi.advanceTimersByTimeAsync(600);
  session().edit("b");
  await vi.advanceTimersByTimeAsync(749);
  expect(execute).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(1);
  expect(execute).toHaveBeenCalledTimes(1);
  expect(execute).toHaveBeenCalledWith("b", "");
  expect(session().playing).toBe(false);
});
it("停止、自動解析オフ、明示実行で予約済みの解析を破棄する", async () => {
  session().edit("stop");
  session().stop();
  await vi.advanceTimersByTimeAsync(800);
  session().edit("off");
  session().setAuto(false);
  await vi.advanceTimersByTimeAsync(800);
  expect(execute).not.toHaveBeenCalled();
  session().setAuto(true);
  await vi.advanceTimersByTimeAsync(1);
  expect(execute).toHaveBeenCalledWith("off", "");
  session().edit("manual");
  await session().run();
  await vi.advanceTimersByTimeAsync(800);
  expect(execute).toHaveBeenCalledTimes(2);
  expect(session().playing).toBe(true);
});
it("編集前の解析が遅れて完了しても反映しない", async () => {
  let finish;
  execute.mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  session().edit("old");
  await vi.advanceTimersByTimeAsync(750);
  expect(session().busy).toBe(true);
  session().edit("new");
  expect(cancel).toHaveBeenCalledOnce();
  await vi.advanceTimersByTimeAsync(750);
  finish({ Err: { message: "stale" } });
  await vi.advanceTimersByTimeAsync(1);
  expect(session().error).toBeUndefined();
  expect(session().source).toBe("new");
});
it("比較中に通常の評価を割り込ませず、閉じた後に保留した編集を評価する", async () => {
  session().edit("new");
  session().setComparing(true);
  await vi.advanceTimersByTimeAsync(1000);
  expect(execute).not.toHaveBeenCalled();
  session().setComparing(false);
  await vi.advanceTimersByTimeAsync(1);
  expect(execute).toHaveBeenCalledWith("new", "");
  expect(execute).toHaveBeenCalledTimes(1);
});
it("要点間の行で停止し、再開するとループ内で再度停止する", async () => {
  execute.mockResolvedValueOnce({
    Ok: [
      "LineExecuted",
      "LineExecuted",
      "LineExecuted",
      "ExecutionFinished",
    ].map((kind, i) => ({
      kind,
      scope: 0,
      line: [2, 4, 4, 6][i],
      step: i + 1,
    })),
  });
  session().toggleBreak(4);
  await session().run();
  session().tick();
  expect(session()).toMatchObject({ playing: false, stoppedAt: 4, step: 2 });
  session().toggle();
  session().tick();
  expect(session()).toMatchObject({ playing: false, stoppedAt: 4, step: 3 });
  session().clearBreaks();
  session().toggle();
  session().tick();
  expect(session()).toMatchObject({
    playing: false,
    step: 4,
    stoppedAt: undefined,
  });
});
it("標準入力だけの変更を再実行し、サンプル別の入力を保持する", async () => {
  const src = session().source;
  session().edit(src, "old");
  await vi.advanceTimersByTimeAsync(600);
  session().edit(src, "new");
  await vi.advanceTimersByTimeAsync(750);
  expect(execute).toHaveBeenCalledTimes(1);
  expect(execute).toHaveBeenCalledWith(src, "new");
  session().load(1);
  expect(execute).toHaveBeenLastCalledWith(session().source, "");
  session().load(0);
  expect(execute).toHaveBeenLastCalledWith(src, "new");
});

it("要素の停止を往復し、編集中のエラーを挟んでも同じ書き込みに戻る", async () => {
  const program = "let mut a=vec![1];\na[0]=2;";
  const events = [
    { kind: "ArrayCreated", name: "a", value: [1], line: 1 },
    { kind: "LineExecuted", line: 2 },
    { kind: "ArrayWrite", name: "a", index: 0, value: 2, line: 2 },
    { kind: "ExecutionFinished", line: 3 },
  ].map((e, i) => ({ ...e, scope: 1, step: i + 1, column: 1 }));
  execute.mockResolvedValue({ Ok: events });
  session().edit(program);
  await session().run(false, 0);
  session().monitor({ name: "a", row: 0 });
  expect(session().dataHits).toEqual([3]);
  session().toggle();
  session().tick();
  session().tick();
  expect(session().step).toBe(3);
  expect(session().playing).toBe(false);
  session().seek(4);
  session().rewind();
  session().tick();
  expect(session().step).toBe(3);
  expect(session().playing).toBe(false);
  session().edit("bad");
  execute.mockResolvedValueOnce({
    Err: { line: 1, column: 1, message: "syntax" },
  });
  await session().run(true);
  session().edit("\n" + program);
  execute.mockResolvedValueOnce({
    Ok: events.map((e) => ({ ...e, line: e.line + 1 })),
  });
  await session().run();
  expect(session().step).toBe(3);
  expect(session().playing).toBe(false);
  expect(session().dataHits).toEqual([3]);
  session().load(1);
  expect(session().cell).toBeUndefined();
});
