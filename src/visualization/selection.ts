import type { Event, Origin } from "../playback/types";
import type { Binding } from "./model";

// Follow a value through local aliases and the parameters of comparison helpers.
export function element(
  all: Event[],
  o: Origin,
  depth = 0,
): Extract<Event, { kind: "ArrayRead" }> | undefined {
  if (depth > 10) return;
  const e = all[o.step - 1];
  if (!e) return;
  if (e.kind === "ArrayRead") return e;
  const flow =
    e.kind === "FunctionEntered" && o.arg !== undefined
      ? e.flow?.args?.[o.arg]
      : e.flow;
  if (!flow || flow.partial || e.flow?.operator) return;
  // Index dependencies precede the array read in an argument such as a[j].
  if (e.kind === "FunctionEntered" && flow.inputs.length > 1) {
    const read = all[flow.inputs.at(-1)!.step - 1];
    if (
      read?.kind === "ArrayRead" &&
      read.flow?.indices?.length === flow.inputs.length - 1 &&
      read.flow.indices.every(
        (idx, i) =>
          idx.step === flow.inputs[i].step && idx.arg === flow.inputs[i].arg,
      )
    )
      return read;
    return;
  }
  if (flow.inputs.length !== 1) return;
  if (
    [
      "FunctionEntered",
      "FunctionReturned",
      "VariableDeclared",
      "VariableChanged",
    ].includes(e.kind)
  )
    return element(all, flow.inputs[0], depth + 1);
}
// Each pass must compare the current best against the entire remaining suffix.
// Require more than one pass and an actual swap, not a scan for a single extremum.
export function selection(events: Event[], all: Event[]): Binding | undefined {
  type Run = {
    name: string;
    n: number;
    start: number;
    best: number;
    next: number;
    swaps: number;
    descending?: boolean;
    invalid: boolean;
  };
  const runs = new Map<string, Run>();
  function advance(r: Run) {
    r.start++;
    r.best = r.start;
    r.next = r.start + 1;
  }
  for (const e of events) {
    if (
      e.kind === "ArrayCreated" &&
      Array.isArray(e.value) &&
      e.value.length >= 3
    ) {
      runs.set(e.name, {
        name: e.name,
        n: e.value.length,
        start: 0,
        best: 0,
        next: 1,
        swaps: 0,
        invalid: runs.has(e.name),
      });
    }
    if (
      e.kind === "ArraySwap" ||
      e.kind === "ArrayWrite" ||
      e.kind === "ArrayRemove" ||
      e.kind === "VariableChanged"
    ) {
      const r = runs.get(e.name);
      if (!r) continue;
      if (
        e.kind !== "ArraySwap" ||
        r.next !== r.n ||
        Math.min(e.left, e.right) !== r.start ||
        Math.max(e.left, e.right) !== r.best
      )
        r.invalid = true;
      else {
        if (r.best !== r.start) r.swaps++;
        advance(r);
      }
    }
    let cmp: Event | undefined = e;
    if (
      e.kind === "VariableDeclared" ||
      e.kind === "ConditionEvaluated" ||
      e.kind === "ArrayWrite"
    ) {
      const returned = e.flow?.inputs
        .map((o) => all[o.step - 1])
        .find((t) => t.kind === "FunctionReturned");
      if (!returned || typeof returned.result !== "boolean") continue;
      cmp = all[returned.step - 2];
      if (cmp?.kind !== "Comparison" || cmp.result !== returned.result)
        continue;
    }
    if (
      cmp.kind !== "Comparison" ||
      !["<", ">"].includes(cmp.op) ||
      !cmp.flow ||
      cmp.flow.partial
    )
      continue;
    const [a, b] =
      cmp.left && cmp.right
        ? [
            { ...cmp.left, value: cmp.lhs },
            { ...cmp.right, value: cmp.rhs },
          ]
        : cmp.flow.inputs.length === 2
          ? cmp.flow.inputs.map((o) => element(all, o))
          : [];
    if (
      !a ||
      !b ||
      a.name !== b.name ||
      a.value !== cmp.lhs ||
      b.value !== cmp.rhs
    )
      continue;
    const r = runs.get(a.name);
    if (!r || r.invalid) continue;
    if (r.start < r.n - 1 && r.next === r.n && r.best === r.start) advance(r);
    const forward = a.index === r.next && b.index === r.best;
    if (!forward && (a.index !== r.best || b.index !== r.next)) {
      r.invalid = true;
      continue;
    }
    const descending = forward === (cmp.op === ">");
    if (r.descending !== undefined && descending !== r.descending)
      r.invalid = true;
    r.descending = descending;
    if (cmp.result) r.best = r.next;
    r.next++;
  }
  for (const r of runs.values()) {
    if (r.start < r.n - 1 && r.next === r.n && r.best === r.start) advance(r);
    if (!r.invalid && r.swaps && r.start === r.n - 1)
      return {
        name: r.name,
        mode: "bars",
        origin: "auto",
        fields: { method: "selection" },
        reason:
          "未整列区間を走査し、" +
          (r.descending ? "最大" : "最小") +
          "候補を区間の先頭へ交換。全区間で確認",
      };
  }
}
