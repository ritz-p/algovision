import { create } from "zustand";
import { flushSync } from "react-dom";
export const useFullPlot = create(() => ({ full: false }));
export function capturePlot<T>(capture: () => T) {
  flushSync(() => useFullPlot.setState({ full: true }));
  try {
    return capture();
  } finally {
    flushSync(() => useFullPlot.setState({ full: false }));
  }
}
export function plotWindow(
  n: number,
  scroll: number,
  width: number,
  gap: number,
  full = false,
) {
  if (full || n <= 96) return [0, n];
  const start = Math.max(
    0,
    Math.floor(Math.min(scroll, Math.max(0, n * gap - width)) / gap) - 4,
  );
  return [start, Math.min(n, start + Math.ceil(width / gap) + 10)];
}

/** Keep absolute cell indices even while displaying one page of a large grid. */
export function gridWindow(
  length: number,
  cols: number,
  focus: number,
  full = false,
) {
  const rows = Math.ceil(length / cols);
  const paged = !full && length > 1024;
  const height = paged ? Math.min(rows, 16) : rows,
    width = paged ? Math.min(cols, 20) : cols;
  const index = Math.max(0, Math.min(length - 1, focus));
  const row = Math.floor(index / cols),
    col = index % cols;
  const top = height ? Math.floor(row / height) * height : 0,
    left = Math.floor(col / width) * width;
  const bottom = Math.min(rows, top + height),
    right = Math.min(cols, left + width);
  const indices: number[] = [];
  for (let r = top; r < bottom; r++) {
    for (let c = left; c < right && r * cols + c < length; c++)
      indices.push(r * cols + c);
  }
  return { indices, top, left, bottom, right, height, width, paged };
}
