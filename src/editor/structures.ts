import {
  minPairHeap,
  minCharPairHeap,
  numericPairHeap,
  heapPair,
  type Event,
} from "../playback/types";
import { trackBindings } from "./traceMaps";

type Kind = "Union-Find" | "BIT" | "セグメント木" | "最小ヒープ";
type Operation =
  | {
      step: number;
      index: number;
      write: boolean;
      value: number | null;
      heap?: number[];
      swapWith?: never;
      replacement?: never;
    }
  | {
      step: number;
      index: number;
      swapWith: number;
      write: true;
      replacement?: never;
    }
  | {
      step: number;
      index?: never;
      swapWith?: never;
      write: true;
      replacement: number[];
    };
export type Structure = {
  kind: Kind;
  charKeys?: boolean;
  name: string;
  start: number;
  initial: number[];
  points: Operation[];
};
export function structures(events: Event[], source: string) {
  const found: Structure[] = [];
  const track = trackBindings<Structure>();
  let active = new Map<string, Structure>();
  for (const e of events) {
    const caller = active;
    active = track(e);
    if (e.kind === "FunctionEntered") {
      e.args.forEach(([name], i) => {
        const b = e.flow?.args?.[i]?.borrow;
        const original = b && caller.get(b.name);
        if (original) active.set(name, original);
      });
    }
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) {
      const n = e.name.split(/__|\./).at(-1)!;
      const tag = e.hint?.fields.algorithm;
      const bit =
        tag === "fenwick" ||
        /^(bit|fenwick)(tree)?$/i.test(n) ||
        (/^(tree|data)$/i.test(n) &&
          /wrapping_neg|lowbit|Fenwick/.test(source));
      const uf =
        e.hint?.mode === "forest" ||
        (/^(parent|parents|par|parent_or_size|p)$/i.test(n) &&
          /union|unite|merge|find|leader|roots/i.test(source));
      const seg =
        tag === "segment" ||
        e.hint?.mode === "segment" ||
        /^(seg|segtree|segment_tree)$/i.test(n) ||
        (/^(tree|data)$/i.test(n) &&
          (/\b(?:SegTree|SegmentTree)\b/i.test(source) ||
            /\b\w+\[\s*2\s*\*[^\]]+\]\s*[+*]/.test(source)) &&
          (!e.value.length ||
            !(e.value.length & (e.value.length + 1)) ||
            n === "tree"));
      const kind =
        e.hint?.fields.kind === minPairHeap ||
        e.hint?.fields.kind === minCharPairHeap
          ? "最小ヒープ"
          : uf
            ? "Union-Find"
            : bit
              ? "BIT"
              : seg
                ? "セグメント木"
                : undefined;
      if (
        kind ||
        e.hint?.fields.kind === "BinaryHeap" ||
        e.flow?.expression?.includes("BinaryHeap")
      ) {
        const item: Structure = {
          name: e.name,
          kind: kind ?? "最小ヒープ",
          start: e.step,
          initial: e.value,
          points: [],
        };
        active.set(e.name, item);
        found.push(item);
      }
    }
    if (
      e.kind === "VariableChanged" &&
      (numericPairHeap(e.layout) || e.layout === "minCharPairs") &&
      Array.isArray(e.value)
    ) {
      let item = active.get(e.name);
      if (!item) {
        item = {
          kind: "最小ヒープ",
          name: e.name,
          start: e.step,
          initial: [],
          points: [],
        };
        found.push(item);
        active.set(e.name, item);
      }
      item.charKeys = e.layout === "minCharPairs";
      item.points.push({
        step: e.step,
        index: 0,
        value: e.value.length / 2,
        write: true,
        heap: e.value,
      });
    } else if (e.kind === "VariableChanged" && Array.isArray(e.value)) {
      const item = active.get(e.name);
      if (item && item.kind !== "最小ヒープ") {
        item.points.push({ step: e.step, write: true, replacement: e.value });
      }
    } else if (e.kind === "ArraySwap") {
      const item = active.get(e.name);
      if (item && item.kind !== "最小ヒープ") {
        item.points.push({
          step: e.step,
          write: true,
          index: e.left,
          swapWith: e.right,
        });
      }
    }
    if (
      e.kind === "ArrayRead" ||
      e.kind === "ArrayWrite" ||
      e.kind === "ArrayRemove"
    ) {
      const item = active.get(e.name);
      if (item && item.kind !== "最小ヒープ")
        item.points.push({
          step: e.step,
          index: e.index,
          write: e.kind !== "ArrayRead",
          // pop is a null write, while remove reports the removed value.
          value: e.kind === "ArrayRemove" ? null : e.value,
        });
    }
  }
  return found.filter((s) => s.points.length);
}
export function coverage(kind: Kind, length: number, i: number) {
  if (kind === "BIT") return i > 0 ? [i - (i & -i), i] : undefined;
  if (kind !== "セグメント木") return;
  const n = Math.ceil(length / 2);
  if ((n & (n - 1)) !== 0) return;
  const node = length % 2 ? i + 1 : i;
  if (!node) return;
  const level = 2 ** Math.floor(Math.log2(node));
  const w = n / level;
  return [(node - level) * w, (node - level + 1) * w];
}
function root(a: number[], i: number) {
  for (let k = 0; k < a.length; k++) {
    if (a[i] === undefined) return;
    if (a[i] < 0 || a[i] === i) return i;
    i = a[i];
  }
}
export function inspect(s: Structure, step: number) {
  let data = s.initial.slice(),
    message = "宣言時",
    current: Operation | undefined;
  for (const p of s.points) {
    if (p.step > step) break;
    current = p;
    if (p.replacement) {
      // Later writes and rewind must never mutate the recorded snapshot.
      data = p.replacement.slice();
      message = s.name + " 全体を更新　" + data.length + " 要素";
      continue;
    }
    if (p.swapWith !== undefined) {
      const i = p.index,
        j = p.swapWith;
      [data[i], data[j]] = [data[j], data[i]];
      message = "交換　" + s.name + "[" + i + "] ↔ " + s.name + "[" + j + "]";
      continue;
    }
    if (p.heap) {
      message =
        (p.heap.length < data.length
          ? "取り出し　" + heapPair(data, 0, s.charKeys)
          : "追加") +
        "　残り " +
        p.value +
        " 組";
      data = p.heap;
      continue;
    }
    const i = p.index,
      old = data[i];
    if (p.value === null) {
      data.splice(i, 1);
      message = "削除　" + s.name + "[" + i + "]　" + old;
      continue;
    }
    message = p.write ? "更新" : "参照";
    if (p.write) {
      if (s.kind === "Union-Find" && old !== undefined && old !== p.value) {
        const from = root(data, i),
          to = root(data, p.value);
        if (p.value < 0) message = "集合サイズ更新";
        else if (from !== undefined && to !== undefined)
          message = from === to ? "経路圧縮" : "集合を統合";
      }
      data[i] = p.value;
    }
    message +=
      "　" +
      s.name +
      "[" +
      i +
      "]　" +
      (p.write ? (old ?? "未設定") + " → " : "") +
      p.value;
  }
  const ranges = data.map((_, i) => coverage(s.kind, data.length, i));
  const groups = new Map<number, number[]>();
  if (s.kind === "Union-Find")
    data.forEach((_, i) => {
      const r = root(data, i);
      if (r !== undefined) {
        if (!groups.has(r)) groups.set(r, []);
        groups.get(r)!.push(i);
      }
    });
  return { data, message, current, ranges, groups };
}
