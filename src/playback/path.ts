import { identity, inputs } from "../inspector/flow";
import type { History } from "./history";
import type { Event, Origin } from "./types";

// Follow a selected writer, including its control dependencies, without the
// depth limit used by the small interactive dependency diagram.
export function causalPath(history: History, roots: Origin[]) {
  const { events } = history,
    seen = new Set<string>(),
    points = new Set<number>(),
    pending = roots.slice();
  let partial = false;
  while (pending.length) {
    const o = pending.pop()!,
      k = identity(o);
    if (seen.has(k)) continue;
    if (seen.size >= 60000) {
      partial = true;
      break;
    }
    seen.add(k);
    const e = events[o.step - 1];
    if (!e) continue;
    points.add(o.step);
    partial ||=
      !!e.flow?.partial ||
      !!(o.arg !== undefined && e.flow?.args?.[o.arg]?.partial);
    for (const src of inputs(history, o))
      if (src.step < o.step) pending.push(src);
    const guard = e.flow?.guard;
    if (guard && guard < o.step) pending.push({ step: guard });
    if (e.kind === "ConditionEvaluated") {
      // Comparisons precede the condition and are not always separate producers.
      for (let j = e.step - 2; j >= 0; j--) {
        const prev = events[j];
        if (prev.kind === "Comparison") {
          if (
            prev.line === e.line ||
            prev.flow?.inputs.some((x) =>
              e.flow?.inputs.some((y) => identity(x) === identity(y)),
            )
          )
            points.add(prev.step);
        } else if (prev.kind !== "ArrayRead") break;
      }
    }
  }
  return { points: [...points].sort((a, b) => a - b), partial };
}

export function phases(events: Event[], path?: string) {
  if (!events.length) return [];
  const first = events.findIndex((e) =>
    [
      "LoopStarted",
      "FunctionEntered",
      "Comparison",
      "ArrayRead",
      "ArrayWrite",
      "ArraySwap",
    ].includes(e.kind),
  );
  const start = first < 0 ? events.length : first;
  let restore = events.findIndex(
    (e) => e.kind === "ArrayWrite" && e.name === path,
  );
  if (restore < 0) restore = events.length;
  const result: { start: number; end: number; name: string }[] = [];
  function append(start: number, end: number, name: string) {
    if (end <= start) return;
    const prev = result.at(-1);
    if (prev?.name === name) prev.end = end;
    else result.push({ name, start: start + 1, end });
  }
  append(0, Math.min(start, restore), "初期化");
  // Group bursts instead of creating a separate marker for every write.
  const width = Math.max(1, Math.ceil((restore - start) / 8));
  for (let a = start; a < restore; a += width) {
    const b = Math.min(restore, a + width);
    let writes = 0,
      tests = 0;
    for (let j = a; j < b; j++) {
      const e = events[j];
      if (
        e.kind === "ArrayWrite" ||
        e.kind === "ArraySwap" ||
        e.kind === "ArrayRemove" ||
        e.kind === "VariableChanged"
      )
        writes++;
      if (e.kind === "Comparison" || e.kind === "ConditionEvaluated") tests++;
    }
    append(a, b, writes && writes * 4 >= tests ? "更新" : "探索");
  }
  append(restore, events.length, "復元");
  return result;
}
