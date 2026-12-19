import { invoke } from "@tauri-apps/api/core";
import type { Diagnostic } from "../playback/types";
export const defaults = {
  at: 0,
  light: false,
  steps: 2000000,
  timeout: 5000,
  interval: 1,
  variable: "",
  function: "",
  line: 0,
};
export type Snapshot = {
  plane_rows?: number;
  row_offsets?: number[];
  bools?: boolean;
  name: string;
  cols: number;
  chars: boolean;
  data: number[];
};
export type Report = {
  checkpoints?: {
    steps: number;
    arrays: Snapshot[];
    scalars: [string, string][];
    omitted: number;
  }[];
  lines: Record<string, { hits: number; steps: number }>;
  functions: Record<string, { hits: number; steps: number }>;
  scalars: [string, string][];
  stopped: boolean;
  steps: number;
  ms: number;
  peak: number | null;
  matched: number;
  output: string;
  omitted: number;
  arrays: Snapshot[];
  changes: [number, number, string, string, number | null, string][];
};
export async function profile(
  source: string,
  stdin: string,
  config = defaults,
) {
  const raw = await invoke<ArrayBuffer>("profile", { source, stdin, config });
  const result: { Ok: Report } | { Err: Diagnostic } = JSON.parse(
    new TextDecoder().decode(raw),
  );
  if ("Err" in result)
    throw Error(result.Err.line + " 行　" + result.Err.message);
  return result.Ok;
}
export function guess(a: Snapshot) {
  if (a.row_offsets) return "可変長配列";
  if (!a.cols) return "配列";
  if (a.chars || /^(grid|board|maze|field)$/i.test(a.name)) return "グリッド";
  if (/^(dp\d*|ways|memo|cost|scores?)$/i.test(a.name)) return "DP 表";
  const n = a.cols;
  if (
    n >= 2 &&
    a.data.length === n * n &&
    a.data.every((x, i) => {
      const r = Math.floor(i / n),
        c = i % n;
      return r === c ? x === 0 : x === a.data[c * n + r];
    }) &&
    (a.data.some(Boolean) || /^(g|graph|adj)$/i.test(a.name))
  )
    return "隣接行列";
  return "行列";
}
export function windowed(a: Snapshot, row: number, col: number, plane = 0) {
  const offsets = a.row_offsets;
  if (offsets) {
    const first = Math.min(
      Math.max(0, Math.floor(row)),
      Math.max(0, offsets.length - 2),
    );
    const left = Math.max(0, Math.floor(col));
    return offsets
      .slice(first, Math.min(first + 10, offsets.length - 1))
      .map((base, j) => {
        const offset = base + left;
        return a.data
          .slice(offset, Math.min(offset + 12, offsets[first + j + 1]))
          .map((value, i) => ({ value, index: offset + i }));
      });
  }
  const width = a.cols || 12;
  const h =
    a.plane_rows ?? (a.cols ? Math.ceil(a.data.length / width) : a.data.length);
  const offsetPlane = a.plane_rows
    ? Math.max(
        0,
        Math.min(Math.floor(plane), a.data.length / (h * width) - 1),
      ) *
      h *
      width
    : 0;
  const start = Math.min(Math.max(Math.floor(row), 0), Math.max(0, h - 1)),
    left = Math.min(Math.max(col, 0), width - 1);
  const available = a.cols ? h - start : Math.ceil((h - start) / width);
  return Array.from({ length: Math.min(10, available) }, (_, j) => {
    const offset =
      offsetPlane + (a.cols ? start * width : start) + j * width + left;
    return a.data
      .slice(offset, offset + Math.min(12, width - left))
      .map((value, i) => ({ value, index: offset + i }));
  });
}
export async function nativeOutput(
  source: string,
  stdin: string,
  signal: AbortSignal,
) {
  const bytes = await invoke<ArrayBuffer>("compile_wasi", { source });
  signal.throwIfAborted();
  return new Promise<string>((resolve, reject) => {
    const worker = new Worker(new URL("./wasi.worker.ts", import.meta.url), {
      type: "module",
    });
    const timeout = setTimeout(() => finish("実行時間が2秒を超えました"), 2000);
    function abort() {
      finish("中断しました");
    }
    function finish(error?: string, output?: string) {
      clearTimeout(timeout);
      worker.terminate();
      signal.removeEventListener("abort", abort);
      if (error) reject(Error(error));
      else resolve(output ?? "");
    }
    signal.addEventListener("abort", abort);
    worker.onmessage = (e) => finish(e.data.error, e.data.output);
    worker.onerror = (e) => finish(e.message || "Wasmを開始できませんでした");
    worker.postMessage({ bytes, stdin }, [bytes]);
  });
}
