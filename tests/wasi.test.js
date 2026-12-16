import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.resetModules();
});

// Exercise the worker's import table without requiring a local WASI toolchain.
async function loadRandomGet() {
  const memory = new WebAssembly.Memory({ initial: 2 });
  const worker = { postMessage: vi.fn() };
  vi.stubGlobal("self", worker);
  vi.spyOn(WebAssembly.Module, "imports").mockReturnValue([
    { module: "wasi_snapshot_preview1", name: "random_get", kind: "function" },
  ]);
  let randomGet;
  vi.spyOn(WebAssembly, "instantiate").mockImplementation(
    async (_, imports) => ({
      exports: {
        memory,
        _start: () => {
          randomGet = imports.wasi_snapshot_preview1.random_get;
        },
      },
    }),
  );
  await import("../src/editor/wasi.worker");
  const bytes = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
  await worker.onmessage({ data: { bytes, stdin: "" } });
  expect(worker.postMessage).toHaveBeenCalledWith({ output: "" });
  return { randomGet, memory };
}

it("ハッシュ用の乱数と Web Crypto の 64 KiB を超える要求を指定範囲だけに書く", async () => {
  const fill = vi.fn((bytes) => bytes.fill(42));
  vi.stubGlobal("crypto", { getRandomValues: fill });
  const { randomGet, memory } = await loadRandomGet();
  const data = new Uint8Array(memory.buffer);
  expect(randomGet(1, 16)).toBe(0);
  expect(data.slice(1, 17)).toEqual(new Uint8Array(16).fill(42));
  expect(data[0]).toBe(0);
  expect(data[17]).toBe(0);
  expect(randomGet(32, 65537)).toBe(0);
  expect(data[32 + 65536]).toBe(42);
  expect(data[32 + 65537]).toBe(0);
  expect(fill.mock.calls.map(([view]) => view.byteLength)).toEqual([
    16, 65536, 1,
  ]);
});

it("範囲外の random_get はメモリを変更せず WASI FAULT を返す", async () => {
  const fill = vi.fn();
  vi.stubGlobal("crypto", { getRandomValues: fill });
  const { randomGet, memory } = await loadRandomGet();
  const end = memory.buffer.byteLength;
  expect(randomGet(end, 0)).toBe(0);
  expect(randomGet(end - 1, 2)).toBe(21);
  expect(randomGet(-1, 1)).toBe(21);
  expect(randomGet(0, -1)).toBe(21);
  expect(fill).not.toHaveBeenCalled();
});
