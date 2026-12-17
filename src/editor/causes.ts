import { graph } from "../inspector/flow";
import { History } from "../playback/history";
import type { Event } from "../playback/types";

// Keep only short labels in the case list. Re-running the selected input
// recovers the full trace at the chosen step.
export function causes(
  events: Event[],
  step: number,
  source: string,
  missing = false,
) {
  const lines = source.split("\n");
  const root = missing
    ? events.findLast((e) => e.kind === "ConditionEvaluated")
    : events[step - 1];
  if (!root || (!missing && root.kind !== "Output")) return;
  const { nodes, partial, edges } = graph(new History(events), {
    step: root.step,
  });
  return {
    missing,
    partial,
    rows: Array.from(nodes, ([id, n]) => {
      const e = events[n.o.step - 1];
      const consumers = edges
        .filter((edge) => edge.from === id)
        .map((edge) => nodes.get(edge.to)!.o.step);
      return {
        line: e.line,
        step: e.step,
        consumers,
        condition: e.kind === "ConditionEvaluated",
        label: n.label.slice(0, 120),
        code: lines[e.line - 1]?.trim().slice(0, 100),
      };
    }),
  };
}
