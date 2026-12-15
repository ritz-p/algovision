import type { Event } from "../playback/types";
import type { Binding } from "./model";

// Follow scalar copies back to a single element. Never traverse an earlier
// accumulator update while looking for the new operand.
export function reduction(events: Event[], all: Event[]): Binding | undefined {
  const previous = new Map<string, Event>();
  const chains = new Map<
    number,
    { source: string; op: string; cells: Set<number> }
  >();
  const arrays = new Set<string>();
  function read(
    e: Event,
    depth = 0,
  ): Extract<Event, { kind: "ArrayRead" }> | undefined {
    if (e.kind === "ArrayRead") return e;
    if (
      depth > 8 ||
      e.kind !== "VariableDeclared" ||
      !e.flow ||
      e.flow.operator
    )
      return;
    const deps = e.flow.inputs.map((o) => all[o.step - 1]);
    const direct = deps.filter((e) => e.kind === "ArrayRead");
    if (direct.length === 1 && e.value === direct[0].value) return direct[0];
    if (deps.length === 1 && e.flow.direct_binding)
      return read(deps[0], depth + 1);
  }
  for (const e of events) {
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) arrays.add(e.name);
    if (e.kind !== "VariableChanged" && e.kind !== "VariableDeclared") continue;
    const prev = previous.get(e.name);
    previous.set(e.name, e);
    if (
      e.kind !== "VariableChanged" ||
      !prev ||
      !("value" in prev) ||
      typeof prev.value !== "number"
    )
      continue;
    const flow = e.flow,
      op = flow?.operator;
    if (
      !flow?.operands ||
      flow.partial ||
      !op ||
      !["+", "*", "^"].includes(op) ||
      !flow.inputs.some((o) => o.step === prev.step)
    )
      continue;
    const [a, b] = flow.operands,
      old = prev.value;
    const candidates = flow.inputs
      .filter((o) => o.step !== prev.step)
      .map((o) => read(all[o.step - 1]))
      .filter((r) => r !== undefined);
    if (candidates.length !== 1) continue;
    const r = candidates[0];
    if (
      !arrays.has(r.name) ||
      !((a === old && b === r.value) || (b === old && a === r.value))
    )
      continue;
    const last = chains.get(prev.step);
    const cells =
      last?.source === r.name && last.op === op
        ? last.cells
        : new Set<number>();
    cells.add(r.index);
    chains.set(e.step, { source: r.name, op, cells });
    if (cells.size >= 3)
      return {
        name: r.name,
        mode: "bars",
        origin: "auto",
        fields: {
          method: op === "+" ? "sum" : op === "*" ? "product" : "xor",
          accumulator: e.name,
        },
        reason:
          r.name +
          " の異なる3要素以上と " +
          e.name +
          " の直前の値を " +
          op +
          " で繰り返し結合",
      };
  }
}
