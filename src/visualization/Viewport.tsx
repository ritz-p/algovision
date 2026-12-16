import { useEffect, useRef, useState, type ReactNode } from "react";
import { Move, Minus, Plus, Scan, Fullscreen } from "lucide-react";
const home = { x: 0, y: 0, z: 1 };
export function Viewport({
  children,
  expanded,
}: {
  children: ReactNode;
  expanded: boolean;
}) {
  const [view, set] = useState(home),
    [pan, toggle] = useState(false),
    [fallback, cover] = useState(false);
  const host = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number } | null>(null);
  useEffect(() => {
    set(home);
    toggle(false);
    cover(false);
  }, [expanded]);
  useEffect(() => {
    function exit(e: KeyboardEvent) {
      if (e.key === "Escape") cover(false);
    }
    window.addEventListener("keydown", exit);
    return () => window.removeEventListener("keydown", exit);
  }, []);
  function zoom(f: number) {
    set((v) => {
      const z = Math.min(4, Math.max(0.5, v.z * f));
      return { z, x: (v.x * z) / v.z, y: (v.y * z) / v.z };
    });
  }
  async function full() {
    if (document.fullscreenElement) {
      await document.exitFullscreen();
      return;
    }
    if (fallback) {
      cover(false);
      return;
    }
    try {
      await host.current!.requestFullscreen();
    } catch {
      cover(true);
    }
  }
  return (
    <div ref={host} className={"viewport" + (fallback ? " cover" : "")}>
      {expanded && (
        <div className="view-tools">
          <button title="縮小" onClick={() => zoom(1 / 1.25)}>
            <Minus size={14} />
          </button>
          <button
            title="表示をリセット"
            onClick={() => {
              set(home);
              toggle(false);
            }}
          >
            <Scan size={14} /> {Math.round(view.z * 100)}%
          </button>
          <button title="拡大" onClick={() => zoom(1.25)}>
            <Plus size={14} />
          </button>
          <button
            title="ドラッグで移動"
            aria-pressed={pan}
            onClick={() => toggle(!pan)}
          >
            <Move size={14} />
            移動
          </button>
          <button title="全画面を切り替え" onClick={full}>
            <Fullscreen size={15} />
            全画面
          </button>
        </div>
      )}
      <div
        className="view-clip"
        style={{
          touchAction: pan ? "none" : "auto",
          cursor: pan ? "grab" : undefined,
        }}
        onWheel={(e) => {
          if (expanded && (pan || e.ctrlKey)) {
            e.stopPropagation();
            zoom(e.deltaY < 0 ? 1.12 : 1 / 1.12);
          }
        }}
        onPointerDown={(e) => {
          if (!pan) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { x: e.clientX - view.x, y: e.clientY - view.y };
        }}
        onLostPointerCapture={() => (drag.current = null)}
        onPointerMove={(e) => {
          const d = drag.current;
          if (!pan || !d) return;
          set((v) => ({ ...v, x: e.clientX - d.x, y: e.clientY - d.y }));
        }}
      >
        <div
          className="view-surface"
          style={{
            pointerEvents: pan ? "none" : undefined,
            transform:
              view === home
                ? undefined
                : "translate(" +
                  view.x +
                  "px," +
                  view.y +
                  "px) scale(" +
                  view.z +
                  ")",
          }}
        >
          {children}
        </div>
      </div>
    </div>
  );
}
