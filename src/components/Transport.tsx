import { useEffect } from "react";
import {
  Pause,
  Play,
  SkipBack,
  SkipForward,
  StepBack,
  StepForward,
  ChevronLeft,
  ChevronRight,
  Gauge,
  ChevronDown,
} from "lucide-react";
import { useSession } from "../store";
import { duration } from "../playback/history";
export function Transport() {
  const {
    history,
    playing,
    step,
    speed,
    tick,
    seek,
    toggle,
    busy,
    focus,
    move,
  } = useSession();
  const total = history.events.length;
  useEffect(() => {
    if (!playing) return;
    const delay = duration(history.events[step - 1], speed);
    const timer = setTimeout(
      tick,
      focus && speed ? Math.max(delay, 440 / speed) : delay,
    );
    return () => clearTimeout(timer);
  }, [playing, step, speed, history, tick, focus]);
  return (
    <footer>
      <div className="buttons">
        <button title="最初に戻る" disabled={!step} onClick={() => seek(0)}>
          <SkipBack />
        </button>
        <button
          title="前の行 (Shift + ←)"
          disabled={!step}
          onClick={() => seek(history.line(step, -1))}
        >
          <StepBack />
        </button>
        <button
          title={focus ? "前の要点 (←)" : "1 ステップ戻る (←)"}
          disabled={!step}
          onClick={() => move(-1)}
        >
          <ChevronLeft />
        </button>
        <button
          className="play"
          title={playing ? "一時停止 (Space)" : "再生 (Space)"}
          disabled={busy}
          onClick={toggle}
        >
          {playing ? (
            <Pause fill="currentColor" />
          ) : (
            <Play fill="currentColor" />
          )}
        </button>
        <button
          title={focus ? "次の要点 (→)" : "1 ステップ進む (→)"}
          disabled={step >= total}
          onClick={() => move(1)}
        >
          <ChevronRight />
        </button>
        <button
          title="次の行 (Shift + →)"
          disabled={step >= total}
          onClick={() => seek(history.line(step, 1))}
        >
          <StepForward />
        </button>
        <button
          title="最後に進む"
          disabled={step >= total}
          onClick={() => seek(total)}
        >
          <SkipForward />
        </button>
      </div>
      <button
        className="focus-toggle"
        aria-pressed={focus}
        title="要点再生では比較・交換・探索などに絞って進みます。クリックで全ステップに切り替え"
        onClick={() => useSession.setState({ focus: !focus })}
      >
        {focus ? "要点再生" : "全ステップ"}
      </button>
      <span className="step">
        ステップ <b>{step}</b> / {total}
      </span>
      <input
        type="range"
        aria-label="タイムライン"
        min="0"
        max={total}
        value={step}
        disabled={!total}
        onChange={(e) => seek(Number(e.target.value))}
        style={{
          background:
            "linear-gradient(to right, var(--mint) " +
            (step / (total || 1)) * 100 +
            "%, #384358 0)",
        }}
      />
      <label className="choose speed">
        <Gauge size={16} />
        {speed ? speed + "×" : "最大"}
        <ChevronDown size={13} />
        <select
          aria-label="再生速度"
          value={speed}
          onChange={(e) =>
            useSession.setState({ speed: Number(e.target.value) })
          }
        >
          {[0.1, 0.25, 0.5, 1, 1.5, 2, 4, 8, 16, 0].map((n) => (
            <option key={n} value={n}>
              {n ? n + "×" : "最大"}
            </option>
          ))}
        </select>
      </label>
    </footer>
  );
}
