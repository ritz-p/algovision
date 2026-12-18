import { decodeValue } from "../playback/types";
import { trackBindings } from "./traceMaps";
import type { Event } from "../playback/types";

export type Binding = {
  name: string;
  scope: number;
  start: number;
  cols: number;
  array: boolean;
};
export type Change = {
  step: number;
  binding: Binding;
  indices?: number[];
  text: string;
};
export function changes(events: Event[]) {
  const track = trackBindings<Binding>(),
    entries: Change[] = [];
  for (const e of events) {
    const active = track(e);
    if (e.kind === "FunctionEntered") {
      for (const [name, raw] of e.args) {
        const { value, cols } = decodeValue(raw);
        const binding = {
          name,
          scope: e.id,
          start: e.step,
          cols: cols ?? 0,
          array: Array.isArray(value),
        };
        active.set(name, binding);
        entries.push({ step: e.step, binding, text: "引数" });
      }
    } else if (e.kind === "ArrayCreated" || e.kind === "VariableDeclared") {
      const binding = {
        name: e.name,
        scope: e.scope,
        start: e.step,
        cols:
          e.kind === "ArrayCreated" && !Array.isArray(e.value)
            ? e.value.cols
            : 0,
        array: e.kind === "ArrayCreated",
      };
      active.set(e.name, binding);
      entries.push({
        step: e.step,
        binding,
        text: binding.array
          ? "配列の作成"
          : "宣言　" + String(e.value).slice(0, 90),
      });
    } else if (
      e.kind === "VariableChanged" ||
      e.kind === "ArrayWrite" ||
      e.kind === "ArrayRemove" ||
      e.kind === "ArraySwap"
    ) {
      const binding = active.get(e.name);
      if (!binding) continue;
      const indices =
        e.kind === "ArraySwap"
          ? [e.left, e.right]
          : e.kind === "VariableChanged"
            ? undefined
            : [e.index];
      const text =
        e.kind === "ArraySwap"
          ? "交換"
          : e.kind === "ArrayRemove" || e.value === null
            ? "削除"
            : Array.isArray(e.value)
              ? "配列の更新"
              : "← " + String(e.value).slice(0, 90);
      entries.push({ step: e.step, binding, indices, text });
    }
  }
  return entries;
}
export function target(name: string, cols: number, i: number) {
  return (
    name +
    (cols
      ? "[" + Math.floor(i / cols) + "][" + (i % cols) + "]"
      : "[" + i + "]")
  );
}
export function searchChanges(entries: Change[], query: string) {
  const q = query.replace(/\s+/g, "");
  if (!q) return entries;
  return entries.filter(
    ({ binding: b, indices }) =>
      b.name === q || indices?.some((i) => target(b.name, b.cols, i) === q),
  );
}
export function heatCounts(
  entries: Change[],
  b: Binding,
  length: number,
  step: number,
) {
  const counts = new Array<number>(length).fill(0);
  for (const e of entries) {
    if (e.step > step) break;
    if (e.binding !== b || e.step === b.start) continue;
    if (e.indices)
      for (const i of new Set(e.indices)) {
        if (i < length) counts[i]++;
      }
    else for (let i = 0; i < length; i++) counts[i]++;
  }
  return counts;
}
