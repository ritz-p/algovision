import type { Event } from "../playback/types";
import type { History } from "../playback/history";
import type { Binding } from "../visualization/model";

type Read = Extract<Event, { kind: "ArrayRead" }>;
type Write = Extract<Event, { kind: "ArrayWrite" }>;
// Follow only inputs of the value. Index producers are kept on the read event.
export function reads(
  events: Event[],
  write: Write,
  mode: "all" | "computed" = "all",
) {
  const queue = [{ event: write as Event, computed: false }],
    visited = new Set<number>(),
    calculated = new Set<number>(),
    result: Read[] = [];
  for (const { event: e, computed } of queue) {
    // The same input can reach a write directly and via an arithmetic expression.
    const seen = mode === "computed" && computed ? calculated : visited;
    if (seen.has(e.step) || visited.size + calculated.size >= 32) continue;
    seen.add(e.step);
    if (e.kind === "ArrayRead") {
      if (mode === "all" || computed) result.push(e);
      continue;
    }
    if (
      e !== write &&
      e.kind !== "VariableDeclared" &&
      e.kind !== "VariableChanged" &&
      e.kind !== "FunctionReturned" &&
      e.kind !== "FunctionEntered"
    )
      continue;
    const derived = computed || !!e.flow?.operator;
    for (const input of e.flow?.inputs ?? []) {
      const src = events[input.step - 1];
      if (src?.kind === "FunctionEntered" && input.arg !== undefined) {
        for (const origin of src.flow?.args?.[input.arg]?.inputs ?? []) {
          if (origin.step < src.step)
            queue.push({ event: events[origin.step - 1], computed: derived });
        }
      } else if (src && src.step < e.step)
        queue.push({ event: src, computed: derived });
    }
  }
  return result;
}
function relaxation(events: Event[], e: Write, width: number, matrix: string) {
  if (e.value === null || !e.flow?.guard) return;
  const deps = reads(events, e);
  for (const cost of deps.filter((r) => r.name === matrix)) {
    const from = Math.floor(cost.index / width),
      to = cost.index % width;
    const base = deps.find((r) => r.name === e.name && r.index === from);
    if (
      base &&
      to === e.index &&
      from !== to &&
      base.value + cost.value === e.value
    )
      return { base, cost, from };
  }
}
// Detect a repeated distance update even when the candidate is inlined or
// routed through temporaries. Only join top-level, unambiguous bindings.
export function weighted(events: Event[]): Binding | undefined {
  const matrices = new Map<string, number>(),
    sizes = new Map<string, number>(),
    names = new Set<string>(),
    duplicate = new Set<string>();
  let depth = 0;
  const writes: Write[] = [];
  for (const e of events) {
    if (e.kind === "FunctionEntered") depth++;
    if (e.kind === "FunctionReturned") depth--;
    if (depth) continue;
    if (e.kind === "ArrayCreated") {
      if (names.has(e.name) || e.scope !== 0) duplicate.add(e.name);
      names.add(e.name);
      if (Array.isArray(e.value)) sizes.set(e.name, e.value.length);
      else if (
        e.value.cols >= 2 &&
        e.value.cols * e.value.cols === e.value.data.length
      )
        matrices.set(e.name, e.value.cols);
    }
    if (e.kind === "ArrayWrite" && e.flow?.guard) writes.push(e);
  }
  if (matrices.size > 8) return;
  const candidates: Binding[] = [];
  for (const [name, width] of matrices) {
    if (duplicate.has(name)) continue;
    const found = new Map<string, Set<number>>();
    for (const e of writes) {
      if (
        sizes.get(e.name) !== width ||
        duplicate.has(e.name) ||
        !relaxation(events, e, width, name)
      )
        continue;
      if (!found.has(e.name)) found.set(e.name, new Set());
      found.get(e.name)!.add(e.index);
    }
    for (const [distance, targets] of found)
      if (targets.size >= 2)
        candidates.push({
          name,
          mode: "graph",
          origin: "auto",
          reason:
            "正方行列の辺と出発点の距離を足し、複数の到着点で条件付き更新",
          fields: { distance },
        });
  }
  return candidates.length === 1 ? candidates[0] : undefined;
}

export function reason(h: History, e: Event, spec?: Binding) {
  if (e.kind === "ArraySwap")
    return e.flow?.guard
      ? "比較条件に従い、2 要素を交換しました。"
      : "2 要素の位置を交換しました。";
  if (e.kind !== "ArrayWrite" || e.value === null) return;
  const state = h.at(e.step);
  const target = state.vars.findLast((v) => v.name === e.name);
  if (spec?.mode === "graph" && e.name === spec.fields.distance) {
    const mat = state.vars.findLast((v) => v.name === spec.name);
    if (mat?.cols) {
      const path = relaxation(h.events, e, mat.cols, spec.name);
      if (path) {
        const { base, cost, from } = path;
        const old = Array.isArray(target?.previous)
          ? target.previous[e.index]
          : undefined;
        return (
          "距離の緩和　頂点 " +
          from +
          " → " +
          e.index +
          "　" +
          base.value +
          " + " +
          cost.value +
          " = " +
          e.value +
          (old === -1
            ? "（初到達）"
            : typeof old === "number" && e.value < old
              ? " < " + old + "　短い経路を採用"
              : "")
        );
      }
    }
  }
  if (spec?.fields.residual === e.name)
    return "増加経路に沿って残余容量を " + e.value + " に変更しました。";
  if (target?.cols && spec?.mode === "grid" && spec.name === e.name) {
    const cols = target.cols;
    const prev = reads(h.events, e).filter(
      (r) => r.name === e.name && r.index !== e.index,
    );
    if (prev.length) {
      const source = prev
        .slice(0, 3)
        .map(
          (r) =>
            "[" +
            Math.floor(r.index / cols) +
            "][" +
            (r.index % cols) +
            "] = " +
            r.value,
        )
        .join("、");
      return (
        "表の遷移　" +
        source +
        " から [" +
        Math.floor(e.index / cols) +
        "][" +
        (e.index % cols) +
        "] に " +
        e.value +
        (prev.length === 1 && prev[0].value === e.value
          ? " を引き継ぎ"
          : " を記録")
      );
    }
  }
  if (spec?.fields.seen === e.name && e.value === 1)
    return "頂点 " + e.index + " を訪問済みにしました。";
  if (spec?.fields.component === e.name)
    return (
      "頂点 " + e.index + " を強連結成分 " + e.value + " に割り当てました。"
    );
  if (spec?.fields.lazy === e.name)
    return "区間に保留した加算値を " + e.value + " に変更しました。";
  if (spec?.fields.z === e.name)
    return "位置 " + e.index + " から先頭と " + e.value + " 文字が一致します。";
  return undefined;
}
