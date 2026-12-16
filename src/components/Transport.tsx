import { phases } from "../playback/path";
import { useMemo } from "react";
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
  const { route, views, reverse, rewind, undoStep } = useSession();
  const path =
    views.primary?.fields.atlas === "skiplist"
      ? undefined
      : views.primary?.fields.path;
  const sections = useMemo(() => phases(history.events, path), [history, path]);
  const total = route?.points.at(-1) ?? history.events.length;
  useEffect(() => {
    if (!playing) return;
    const delay = duration(
      history.events[(reverse ? (undoStep ?? step) : step) - 1],
      speed,
    );
    const timer = setTimeout(
      tick,
      focus && speed ? Math.max(delay, 440 / speed) : delay,
    );
    return () => clearTimeout(timer);
  }, [playing, step, speed, history, tick, focus, reverse, undoStep]);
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
          title={reverse && playing ? "逆再生を一時停止" : "逆再生"}
          aria-pressed={reverse && playing}
          disabled={busy || !total}
          onClick={rewind}
        >
          {reverse && playing ? (
            <Pause />
          ) : (
            <Play style={{ transform: "rotate(180deg)" }} />
          )}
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
        aria-pressed={!!route || focus}
        title={
          route
            ? "依存再生を解除します"
            : "要点再生では比較・交換・探索などに絞って進みます。クリックで全ステップに切り替え"
        }
        onClick={() =>
          useSession.setState(
            route ? { route: undefined, playing: false } : { focus: !focus },
          )
        }
      >
        {route
          ? (route.partial ? "一部" : "") +
            "依存 " +
            route.points.length +
            "件 ×"
          : focus
            ? "要点再生"
            : "全ステップ"}
      </button>
      <span className="step">
        ステップ <b>{step}</b> / {total}
      </span>
      <div className="time-track">
        <div className="phase-track" aria-label="推定フェーズ">
          {!route ? (
            sections.map(({ start, end, name }) => (
              <button
                key={start}
                title={name + " " + start + "–" + end}
                aria-current={step >= start && step <= end}
                style={{ flex: Math.max(0.8, ((end - start + 1) * 9) / total) }}
                onClick={() => seek(start)}
              >
                {name}
              </button>
            ))
          ) : (
            <span>関連操作のみ再生中 ・ 左の × で解除</span>
          )}
        </div>
        <input
          type="range"
          aria-label="タイムライン"
          min="0"
          max={total}
          value={step}
          disabled={!total}
          onChange={(e) => {
            const at = Number(e.target.value);
            seek(
              route && at ? (route.points.find((x) => x >= at) ?? total) : at,
            );
          }}
          style={{
            background:
              "linear-gradient(to right, var(--mint) " +
              (step / (total || 1)) * 100 +
              "%, #384358 0)",
          }}
        />
      </div>{" "}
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
