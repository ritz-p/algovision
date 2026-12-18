import { decodeValue } from "../playback/types";
import type { Event } from "../playback/types";
import { trackBindings } from "./traceMaps";
import { reads } from "../explore/explain";

export type Difference = {
  target: string;
  actual: { step: number; line: number; value: string; inputs: string[] };
  reference: { step: number; line: number; value: string; inputs: string[] };
};
type Write = Extract<
  Event,
  {
    kind:
      | "VariableChanged"
      | "VariableDeclared"
      | "ArrayWrite"
      | "ArrayCreated"
      | "ArraySwap"
      | "ArrayRemove";
  }
>;
type Sample = {
  e: Write;
  value: number | string | boolean | null;
  target: string;
};
function* updates(events: Event[]) {
  const track = trackBindings<{ id: string; cols: number; data?: number[] }>();
  const counts = new Map<string, number>();
  const calls = ["main"];
  for (const e of events) {
    const active = track(e);
    if (e.kind === "FunctionEntered") {
      calls.push(e.function);
      // Parameters have no declaration events. Count calls separately from
      // same-named locals, and keep a private copy for subsequent swaps.
      const key = "call:" + e.function;
      const call = (counts.get(key) ?? 0) + 1;
      counts.set(key, call);
      for (const [name, raw] of e.args) {
        const { value, cols } = decodeValue(raw);
        active.set(name, {
          id: key + "#" + call + "." + name,
          cols: cols ?? 0,
          data: Array.isArray(value) ? value.slice() : undefined,
        });
      }
    }
    if (e.kind === "FunctionReturned") calls.pop();
    if (e.kind === "VariableDeclared" || e.kind === "ArrayCreated") {
      const n = calls.at(-1) + "." + e.name;
      const k = (counts.get(n) ?? 0) + 1;
      counts.set(n, k);
      active.set(e.name, {
        id: n + "#" + k,
        cols:
          e.kind === "ArrayCreated" && !Array.isArray(e.value)
            ? e.value.cols
            : 0,
      });
    }
    if (
      e.kind !== "VariableDeclared" &&
      e.kind !== "ArrayCreated" &&
      e.kind !== "VariableChanged" &&
      e.kind !== "ArrayWrite" &&
      e.kind !== "ArrayRemove" &&
      e.kind !== "ArraySwap"
    )
      continue;
    const b = active.get(e.name);
    if (!b) continue;
    const cell = (i: number) =>
      e.name +
      (b.cols
        ? "[" + Math.floor(i / b.cols) + "][" + (i % b.cols) + "]"
        : "[" + i + "]");
    function* one(e: Write, target: string, value: Sample["value"]) {
      const key = b!.id + ":" + target;
      const count = (counts.get(key) ?? 0) + 1;
      counts.set(key, count);
      yield { key: key + "@" + count, event: { e, target, value } };
    }
    if (e.kind === "ArrayWrite") {
      if (b.data) {
        if (e.value === null) b.data.pop();
        else b.data[e.index] = e.value;
      }
      yield* one(e, cell(e.index), e.value);
    } else if (e.kind === "ArrayRemove") {
      b.data?.splice(e.index, 1);
      yield* one(e, cell(e.index), "削除 " + e.value);
    } else if (e.kind === "ArraySwap") {
      const a = b.data;
      if (!a) continue;
      [a[e.left], a[e.right]] = [a[e.right], a[e.left]];
      yield* one(e, cell(e.left), a[e.left]);
      yield* one(e, cell(e.right), a[e.right]);
    } else if (e.kind === "ArrayCreated" || Array.isArray(e.value)) {
      const data = Array.isArray(e.value)
        ? e.value
        : e.kind === "ArrayCreated" && !Array.isArray(e.value)
          ? e.value.data
          : [];
      b.data = data.slice();
      yield* one(e, e.name + ".len", data.length);
      for (const [i, x] of data.entries()) yield* one(e, cell(i), x);
    } else if (
      typeof e.value === "number" ||
      typeof e.value === "boolean" ||
      typeof e.value === "string"
    ) {
      yield* one(e, e.name, e.value);
    }
  }
}
function detail({ e, value }: Sample, events: Event[]) {
  const inputs =
    e.kind === "ArrayWrite"
      ? reads(events, e)
          .slice(0, 6)
          .map((r) => r.name + "[" + r.index + "] = " + r.value)
      : [];
  return {
    step: e.step,
    line: e.line,
    value: String(value).slice(0, 100),
    inputs,
  };
}
// Pair by function, declaration occurrence, cell and write ordinal. Only
// compare operations present on both sides, never unrelated absolute steps.
export function divergence(
  actual: Event[],
  reference: Event[],
): Difference | undefined {
  const oracle = new Map<string, Sample>();
  for (const { key, event } of updates(reference)) {
    if (oracle.size >= 60000) break;
    oracle.set(key, event);
  }
  let budget = 60000;
  for (const { key, event } of updates(actual)) {
    if (--budget < 0) break;
    const right = oracle.get(key);
    if (right && event.value !== right.value)
      return {
        target: event.target,
        actual: detail(event, actual),
        reference: detail(right, reference),
      };
  }
}
