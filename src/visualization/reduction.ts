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
// Detect running extrema from observed decisions, including scalar temporaries.
// Check both the comparison inputs and the value written under its guard.
export function extrema(events: Event[], all: Event[]): Binding | undefined {
  type Read = Extract<Event, { kind: "ArrayRead" }>;
  const bindings = new Map<
      string,
      { id: number; scope: number; writer: number }[]
    >(),
    readIds = new Map<number, number>(),
    sources = new Map<number, Read>();
  const trials = new Map<
    string,
    {
      binding: number;
      indices: Set<number>;
      accepted: Map<number, Read>;
      writes: number;
      name: string;
      accumulator: string;
      method: string;
      invalid: boolean;
    }
  >();
  const ref = (e: Event) => (e.kind === "ArrayRead" ? e : sources.get(e.step));
  for (const e of events) {
    if (e.kind === "ScopeExited") {
      for (const stack of bindings.values())
        if (stack.at(-1)?.scope === e.scope) stack.pop();
    }
    if (e.kind === "ArrayCreated" || e.kind === "VariableDeclared") {
      const stack = bindings.get(e.name) ?? [];
      stack.push({ id: e.step, scope: e.scope, writer: e.step });
      bindings.set(e.name, stack);
    }
    if (e.kind === "ArrayRead") {
      const id = bindings.get(e.name)?.at(-1)?.id;
      if (id) readIds.set(e.step, id);
    }
    if (e.kind === "VariableDeclared" || e.kind === "VariableChanged") {
      const inputs = (e.flow?.inputs ?? [])
        .map((o) => ref(all[o.step - 1]))
        .filter((x) => !!x);
      if (
        !e.flow?.operator &&
        inputs.length === 1 &&
        inputs[0].value === e.value
      )
        sources.set(e.step, inputs[0]);
      const active = bindings.get(e.name)?.at(-1);
      if (active) active.writer = e.step;
      if (e.kind === "VariableChanged" && active) {
        for (const trial of trials.values()) {
          if (trial.binding !== active.id || trial.invalid) continue;
          const guard = e.flow?.guard,
            source = sources.get(e.step);
          const expected = guard ? trial.accepted.get(guard) : undefined;
          if (
            !guard ||
            !expected ||
            !source ||
            readIds.get(source.step) !== readIds.get(expected.step) ||
            source.index !== expected.index ||
            source.value !== expected.value
          )
            trial.invalid = true;
          else {
            trial.accepted.delete(guard);
            trial.writes++;
          }
        }
      }
    }
    if (
      e.kind !== "Comparison" ||
      !["<", "<=", ">", ">="].includes(e.op) ||
      e.flow?.partial
    )
      continue;
    const guard = all[e.step];
    if (guard?.kind !== "ConditionEvaluated" || guard.result !== e.result)
      continue;
    const deps = e.flow?.inputs.map((o) => all[o.step - 1]) ?? [];
    for (const old of deps) {
      if (
        (old.kind !== "VariableChanged" && old.kind !== "VariableDeclared") ||
        bindings.get(old.name)?.at(-1)?.writer !== old.step ||
        typeof old.value !== "number"
      )
        continue;
      const candidates = deps
        .filter((d) => d.step !== old.step)
        .map(ref)
        .filter((x) => !!x);
      if (candidates.length !== 1) continue;
      const r = candidates[0];
      const array = readIds.get(r.step),
        binding = bindings.get(old.name)!.at(-1)!.id;
      if (!array || r.value === old.value) continue;
      const first = r.value === e.lhs && old.value === e.rhs;
      if (!first && !(r.value === e.rhs && old.value === e.lhs)) continue;
      const method = first === e.op.startsWith(">") ? "maxScan" : "minScan";
      const key = [array, binding, method].join("/");
      let t = trials.get(key);
      if (!t) {
        t = {
          binding,
          name: r.name,
          accumulator: old.name,
          method,
          indices: new Set(),
          accepted: new Map(),
          writes: 0,
          invalid: false,
        };
        trials.set(key, t);
      }
      t.indices.add(r.index);
      if (e.result) t.accepted.set(guard.step, r);
    }
  }
  for (const t of trials.values())
    if (!t.invalid && t.indices.size >= 3 && t.writes && !t.accepted.size) {
      return {
        name: t.name,
        mode: "bars",
        origin: "auto",
        fields: { method: t.method, accumulator: t.accumulator },
        reason:
          t.name +
          " の " +
          t.indices.size +
          " 要素を " +
          t.accumulator +
          " と比較し、条件成立時に候補を代入",
      };
    }
}
// Pair swaps with their mirrors. A temporary holding an element may cross the
// first of two writes, but the second write still has to refer to the old cell.
export function reversal(events: Event[], all: Event[]): Binding | undefined {
  type Read = Extract<Event, { kind: "ArrayRead" }>;
  const copies = new Map<number, Read>();
  const active = new Map<string, { id: number; scope: number }[]>();
  const reads = new Map<number, number>();
  const arrays = new Map<
    number,
    {
      name: string;
      size: number;
      done: Set<number>;
      invalid: boolean;
      pending?: { index: number; read: Read; step: number };
    }
  >();
  const origin = (e: Event) => {
    if (e.flow?.partial || e.flow?.operator) return;
    const from = e.flow?.inputs
      .map((o) => all[o.step - 1])
      .map((t) => (t.kind === "ArrayRead" ? t : copies.get(t.step)))
      .filter((x) => !!x);
    return from?.length === 1 ? from[0] : undefined;
  };
  for (const e of events) {
    if (e.kind === "ScopeExited") {
      for (const stack of active.values())
        while (stack.at(-1)?.scope === e.scope) stack.pop();
    }
    if (e.kind === "ArrayCreated" || e.kind === "VariableDeclared") {
      const stack = active.get(e.name) ?? [];
      stack.push({ id: e.step, scope: e.scope });
      active.set(e.name, stack);
    }
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) {
      arrays.set(e.step, {
        name: e.name,
        size: e.value.length,
        done: new Set(),
        invalid: false,
      });
      continue;
    }
    if (e.kind === "VariableDeclared") {
      const r = origin(e);
      if (r && e.value === r.value) copies.set(e.step, r);
    }
    if (!("name" in e)) continue;
    const id = active.get(e.name)?.at(-1)?.id;
    if (!id) continue;
    if (e.kind === "ArrayRead") reads.set(e.step, id);
    const a = arrays.get(id);
    if (!a || a.invalid) continue;
    if (e.kind === "VariableChanged" || e.kind === "ArrayRemove")
      a.invalid = true;
    if (e.kind !== "ArrayWrite" && e.kind !== "ArraySwap") continue;
    let left, right;
    if (e.kind === "ArrayWrite") {
      const r = origin(e);
      if (
        !r ||
        reads.get(r.step) !== id ||
        r.name !== e.name ||
        e.value !== r.value
      ) {
        a.invalid = true;
        continue;
      }
      if (!a.pending) {
        a.pending = { read: r, index: e.index, step: e.step };
        continue;
      }
      left = a.pending.index;
      right = e.index;
      if (
        a.pending.read.index !== right ||
        r.index !== left ||
        r.step >= a.pending.step
      )
        a.invalid = true;
      a.pending = undefined;
    } else {
      left = e.left;
      right = e.right;
    }
    const k = Math.min(left, right);
    if (left + right !== a.size - 1 || a.done.has(k)) a.invalid = true;
    if (left !== right) a.done.add(k);
  }
  for (const [id, a] of arrays)
    if (
      active.get(a.name)?.at(-1)?.id === id &&
      a.size >= 4 &&
      !a.invalid &&
      !a.pending &&
      a.done.size === Math.floor(a.size / 2)
    )
      return {
        name: a.name,
        mode: "cells",
        origin: "auto",
        fields: { method: "reverse" },
        reason: "左右対称の " + a.done.size + " 組をそれぞれ一度ずつ交換",
      };
}
