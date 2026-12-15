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
