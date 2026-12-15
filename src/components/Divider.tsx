import type { PointerEvent } from "react";
export function Divider({
  vertical = false,
  resize,
}: {
  vertical?: boolean;
  resize: (n: number) => void;
}) {
  function move(e: PointerEvent<HTMLDivElement>) {
    if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
    const box = e.currentTarget.parentElement!.getBoundingClientRect();
    resize(
      vertical
        ? (e.clientX - box.left) / box.width
        : (e.clientY - box.top) / box.height,
    );
  }
  return (
    <div
      className={vertical ? "divider vertical" : "divider"}
      onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
      onPointerMove={move}
    />
  );
}
