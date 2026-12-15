import { useLayoutEffect, useRef, useState } from "react";
export const mix = (from: number, to: number, t: number) =>
  from + (to - from) * t;
export function swapPosition(
  index: number,
  left: number,
  right: number,
  gap: number,
  t: number,
  lift: number,
) {
  const from = index === left ? right : index === right ? left : index;
  return {
    offset: (from - index) * gap * (1 - t),
    rise: Math.sign(from - index) * lift * 4 * t * (1 - t),
  };
}
export function drawSegment(
  index: number,
  count: number,
  t: number,
  reverse: boolean,
) {
  const fraction = Math.max(0, Math.min(1, t * count - index));
  return (1 - fraction) * (reverse ? -1 : 1);
}
// Only interpolate between successive playback renders. Seeking, pausing and
// changing speed cancel the old frame loop and display the exact destination.
export function useMotion<T>(value: T, step: number, ms: number) {
  const last = useRef({ step, value });
  const [from, setFrom] = useState<T | null>(null);
  const [t, set] = useState(1);
  useLayoutEffect(() => {
    const old = last.current;
    last.current = { step, value };
    if (!ms || step === old.step) {
      setFrom(null);
      set(1);
      return;
    }
    setFrom(() => old.value);
    set(0);
    const start = performance.now();
    let id = requestAnimationFrame(frame);
    function frame(now: number) {
      const u = Math.max(0, Math.min(1, (now - start) / ms));
      set(u * u * (3 - 2 * u));
      if (u < 1) id = requestAnimationFrame(frame);
      else setFrom(null);
    }
    return () => cancelAnimationFrame(id);
    // A rendered snapshot may be a fresh object on each animation frame.
  }, [step, ms]);
  return { from, t: ms ? t : 1 };
}
export function arc(
  start: { x: number; y: number },
  end: { x: number; y: number },
  t: number,
) {
  const dx = end.x - start.x,
    dy = end.y - start.y;
  const bend = Math.min(0.28, 32 / (Math.hypot(dx, dy) || 1)) * 4 * t * (1 - t);
  return {
    x: mix(start.x, end.x, t) - dy * bend,
    y: mix(start.y, end.y, t) + dx * bend,
  };
}
