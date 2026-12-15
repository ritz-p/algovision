import type { History } from "../playback/history";
import type { Event } from "../playback/types";
import { transition } from "./transition";
export function equation(h: History, e?: Event) {
  if (!e) return "";
  if (
    e.kind === "Comparison" &&
    typeof e.lhs === "number" &&
    typeof e.rhs === "number"
  )
    return (
      e.lhs + " " + e.op + " " + e.rhs + " → " + (e.result ? "成立" : "不成立")
    );
  if (
    e.kind !== "ArrayWrite" &&
    e.kind !== "VariableDeclared" &&
    e.kind !== "VariableChanged" &&
    e.kind !== "FunctionReturned"
  )
    return "";
  const value = e.kind === "FunctionReturned" ? e.result : e.value;
  if (typeof value !== "number") return "";
  let target = e.kind === "FunctionReturned" ? "戻り値" : e.name;
  if (e.kind === "ArrayWrite") {
    const cols = h.at(e.step).vars.findLast((v) => v.name === e.name)?.cols;
    target += cols
      ? "[" + Math.floor(e.index / cols) + "][" + (e.index % cols) + "]"
      : "[" + e.index + "]";
    if (cols) {
      const choice = transition(h.events, e, cols);
      if (choice && choice.decision >= 0) {
        const [a, b] = choice.pair.map((p) => p.value);
        const kind =
          a === b ? "同値" : value === Math.min(a, b) ? "min" : "max";
        return (
          target +
          " = " +
          kind +
          "(" +
          a +
          ", " +
          b +
          ") = " +
          value +
          "　" +
          choice.comparison +
          " で候補 " +
          (choice.decision + 1) +
          " を採用"
        );
      }
    }
  }
  const op = e.flow?.operator,
    args = e.flow?.operands;
  if (!op || !args) return "";
  return target + " = " + args[0] + " " + op + " " + args[1] + " = " + value;
}
