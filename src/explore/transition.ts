import type { Event } from "../playback/types";

// Only explain candidates that actually supplied a comparison operand or
// the stored value. Index expressions and unrelated reads are not candidates.
export function transition(
  events: Event[],
  write: Extract<Event, { kind: "ArrayWrite" }>,
  cols: number,
) {
  const name = write.name;
  const cell = (i: number) =>
    "[" + Math.floor(i / cols) + "][" + (i % cols) + "]";
  const sources = (e: Event) =>
    (e.flow?.inputs ?? []).map((o) => events[o.step - 1]);
  function term(e: Event) {
    if (e.kind === "ArrayRead" && e.name === name)
      return {
        indices: [e.index],
        formula: cell(e.index) + " = " + e.value,
        value: e.value,
        step: e.step,
      };
    if (
      (e.kind !== "VariableDeclared" && e.kind !== "VariableChanged") ||
      typeof e.value !== "number"
    )
      return;
    const parts = sources(e).filter((r) => r.kind === "ArrayRead");
    if (!parts.some((r) => r.name === name)) return;
    const labels = parts.map((r) =>
      r.name === name ? cell(r.index) : r.name + "[" + r.index + "]",
    );
    let formula = e.flow?.expression ?? e.name;
    if (parts.length === 1 && parts[0].value === e.value) formula = labels[0];
    else if (
      e.flow?.operator === "+" &&
      parts.length === 2 &&
      parts[0].value + parts[1].value === e.value
    )
      formula =
        labels.join(" + ") + " = " + parts[0].value + " + " + parts[1].value;
    else if (
      parts.length === 1 &&
      e.flow?.operator === "+" &&
      /\+\s*1$/.test(formula) &&
      parts[0].value + 1 === e.value
    )
      formula = labels[0] + " + 1";
    return {
      indices: parts.filter((r) => r.name === name).map((r) => r.index),
      formula: formula + " = " + e.value,
      value: e.value,
      step: e.step,
    };
  }
  const producer = sources(write).find(
    (e) => e.kind === "VariableDeclared" || e.kind === "VariableChanged",
  );
  if (
    !producer ||
    !("value" in producer) ||
    producer.value !== write.value ||
    !write.flow?.direct_binding
  )
    return;
  const chosen = term(producer) ?? sources(producer).map(term).find(Boolean);
  if (!chosen || chosen.value !== write.value) return;
  for (let i = write.step - 2; i >= Math.max(0, write.step - 96); i--) {
    const e = events[i];
    if (
      e.kind === "LoopIteration" ||
      e.kind === "ArrayWrite" ||
      e.kind === "FunctionReturned"
    )
      break;
    if (e.kind !== "Comparison" || !["<", ">", "<=", ">="].includes(e.op))
      continue;
    const pair = sources(e)
      .map(term)
      .filter((t) => t !== undefined);
    if (pair.length !== 2 || pair[0].value !== e.lhs || pair[1].value !== e.rhs)
      continue;
    const winner = pair.find(
      (t) => t.step === chosen.step || t.formula === chosen.formula,
    );
    if (!winner && !(producer.flow?.guard && producer.step > e.step)) continue;
    const decision = winner ? (winner === pair[0] ? 0 : 1) : -1;
    return {
      pair,
      decision,
      chosen,
      comparison:
        e.lhs +
        " " +
        e.op +
        " " +
        e.rhs +
        " → " +
        (e.result ? "成立" : "不成立"),
      target: cell(write.index),
    };
  }
}
