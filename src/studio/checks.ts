import type { History } from "../playback/history";
import type { State } from "../playback/types";

export const rules = {
  bubble_sort: "バブルソート ・ 末尾の確定",
  selection_sort: "選択ソート ・ 先頭の確定",
  insertion_sort: "挿入ソート ・ 先頭の整列",
  binary: "二分探索 ・ 候補の保持",
  avl: "AVL 木 ・ 順序と高さの差",
};
export type Rule = keyof typeof rules;
type Check = { step: number; reason: string; ok: boolean };
const value = (s: State, name: string) =>
  s.vars.find((v) => v.name === name && v.scope === 0)?.value;
const sorted = (a: number[]) => a.slice().sort((a, b) => a - b);
function tree(s: State) {
  const keys = value(s, "keys"),
    l = value(s, "left"),
    r = value(s, "right"),
    root = value(s, "root"),
    nil = value(s, "nil");
  if (
    !Array.isArray(keys) ||
    !Array.isArray(l) ||
    !Array.isArray(r) ||
    typeof root !== "number" ||
    typeof nil !== "number"
  )
    return "木の変数が不足しています";
  const left = l,
    right = r,
    values = keys;
  const visited = new Set<number>();
  function height(i: number, lo: number, hi: number): number {
    if (i === nil) return 0;
    if (visited.has(i))
      throw Error("循環または複数の親があります ・ 節点 " + i);
    visited.add(i);
    const k = values[i];
    if (!(lo < k && k < hi))
      throw Error("探索木の順序または参照先が不正です ・ 節点 " + i);
    const a = height(left[i], lo, k),
      b = height(right[i], k, hi);
    if (Math.abs(a - b) > 1)
      throw Error(
        "キー " +
          k +
          " の左の高さ " +
          a +
          " と右の高さ " +
          b +
          " の差が 1 を超えました",
      );
    return 1 + Math.max(a, b);
  }
  try {
    height(root, -Infinity, Infinity);
  } catch (e) {
    return (e as Error).message;
  }
}
export function checks(h: History, mode: Rule, name: string): Check[] {
  const start = h.events.find((e) => e.kind === "LoopStarted" && e.scope === 0);
  if (!start) return [];
  const total = h.events.length,
    initial = h.at(start.step);
  const a = value(initial, name);
  if (mode !== "avl" && !Array.isArray(a)) return [];
  const original = Array.isArray(a) ? a : [];
  const goal = sorted(original);
  const rows: Check[] = [];
  function report(step: number, error?: string) {
    rows.push({ step, ok: !error, reason: error || "成立" });
  }
  if (
    mode === "avl" &&
    ["keys", "left", "right", "root", "nil"].some(
      (k) => value(initial, k) === undefined,
    )
  )
    return [];
  if (mode === "binary") {
    const key = value(initial, "key");
    if (typeof key !== "number") return [];
    if (original.some((v, i) => goal[i] !== v)) {
      report(start.step, "入力が昇順ではありません");
      return rows;
    }
    const present = original.includes(key);
    const steps = h.events
      .filter(
        (e) =>
          e.step > start.step &&
          e.kind === "VariableChanged" &&
          ["lo", "hi", "hit"].includes(e.name),
      )
      .map((e) => e.step);
    for (const step of [start.step, ...steps, total]) {
      const state = h.at(step),
        lo = value(state, "lo"),
        hi = value(state, "hi"),
        hit = value(state, "hit");
      if (
        typeof lo !== "number" ||
        typeof hi !== "number" ||
        typeof hit !== "number"
      )
        return [];
      const bounds = "[" + lo + ", " + hi + ")";
      const error =
        lo < 0 || hi > original.length || lo > hi
          ? "探索範囲が不正です " + bounds
          : hit !== original.length
            ? original[hit] !== key
              ? "発見位置 " + hit + " がキー " + key + " と一致しません"
              : undefined
            : present && !original.slice(lo, hi).includes(key)
              ? "候補 " + bounds + " からキー " + key + " が消えました"
              : step === total && present
                ? "キーを発見する前に終了しました"
                : undefined;
      report(step, error);
      if (error) break;
    }
    return rows;
  }
  // Inspect the completed pass before the next iteration, never a half-written swap.
  const steps = h.events
    .filter(
      (e) =>
        e.kind === "LoopIteration" &&
        e.line === start.line &&
        e.column === start.column &&
        e.scope === start.scope,
    )
    .slice(1)
    .map((e) => e.step - 1);
  steps.push(total);
  for (const [i, step] of steps.entries()) {
    const state = h.at(step);
    if (mode === "avl") {
      const err = tree(state);
      report(step, err);
      if (err) break;
      continue;
    }
    const v = value(state, name);
    if (!Array.isArray(v)) return [];
    const n = goal.length,
      k =
        step === total
          ? n
          : Math.min(n, i + 1 + Number(mode === "insertion_sort"));
    const from = mode === "bubble_sort" ? n - k : 0;
    const expected =
      mode === "insertion_sort"
        ? sorted(original.slice(0, k))
        : goal.slice(from, from + k);
    const bad = expected.findIndex((x, j) => x !== v[from + j]);
    const error =
      v.length !== n
        ? "長さが変化しました"
        : bad !== -1
          ? name +
            "[" +
            (from + bad) +
            "] の期待値 " +
            expected[bad] +
            "、実際 " +
            v[from + bad]
          : sorted(v).some((x, j) => x !== goal[j])
            ? "要素の個数または値が変わりました"
            : undefined;
    report(step, error);
    if (error) break;
  }
  return rows;
}
