// The standalone entry receives data only. It never evaluates user code.
import { createRoot } from "react-dom/client";
import { useEffect, useRef } from "react";
import { useSession } from "../store";
import { History } from "../playback/history";
import { infer } from "../visualization/infer";
import { stops } from "../playback/focus";
import { ArrayView } from "../visualization/ArrayView";
import { Transport } from "../components/Transport";
import { guide } from "./guide";
import "../style.css";
import "./studio.css";

const data = JSON.parse(document.getElementById("trace")!.textContent!);
const history = new History(data.events),
  views = infer(data.source, data.events);
const lines: string[] = data.source.split("\n");
useSession.setState({
  history,
  views,
  points: stops(
    data.events,
    views.primary,
    !views.primary?.fields.atlas &&
      history.tree.automatic &&
      views.primary?.origin !== "comment",
  ),
  source: data.source,
  step: data.step,
  auto: false,
  focus: data.focus,
});
function Replay() {
  const { step, selection, seek } = useSession();
  const state = history.at(step),
    e = history.events[step - 1];
  const active = useRef<HTMLDivElement>(null);
  useEffect(() => {
    active.current?.scrollIntoView({ block: "nearest" });
  }, [e?.line]);
  return (
    <main className="standalone">
      <header>
        <b>algovision</b> 実行記録 <span className="spacer" />
        {e?.line} 行目
      </header>
      <div className="replay-body">
        <div className="replay-source">
          {lines.map((line, i) => (
            <div
              key={i}
              className={e?.line === i + 1 ? "here" : ""}
              ref={e?.line === i + 1 ? active : null}
            >
              <span>{i + 1}</span>
              {line}
            </div>
          ))}
        </div>
        <ArrayView vars={state.vars} calls={state.calls} event={e} />
      </div>
      <div className="coach-note">
        {selection && (
          <button onClick={() => useSession.setState({ selection: undefined })}>
            解除
          </button>
        )}
        {guide(history, e, views.primary)}
        {state.outputs.slice(-2).map((i) => (
          <code key={i} onClick={() => seek(i + 1)}>
            {linesOfOutput(i)}
          </code>
        ))}
      </div>
      <Transport />
    </main>
  );
}
function linesOfOutput(i: number) {
  const e = history.events[i];
  return e.kind === "Output" ? e.text : "";
}
createRoot(document.getElementById("root")!).render(<Replay />);
