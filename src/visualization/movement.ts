import type { Event } from "../playback/types";
import type { Binding } from "./model";
// Match a complete series of insertions. Validate each shifted value, the saved
// key, and the sorted prefix, including passes that performed no writes.
export function insertion(events: Event[]): Binding | undefined {
  const sequences = new Map<
    string,
    {
      data: number[];
      active: number;
      last: number;
      key: number;
      passes: number;
      dir: number;
      invalid: boolean;
    }
  >();
  for (const e of events) {
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) {
      sequences.set(e.name, {
        data: e.value.slice(),
        active: -1,
        last: 0,
        key: 0,
        passes: 0,
        dir: 0,
        invalid: sequences.has(e.name),
      });
      continue;
    }
    if (
      e.kind !== "ArraySwap" &&
      e.kind !== "ArrayWrite" &&
      e.kind !== "ArrayRemove" &&
      e.kind !== "VariableChanged"
    )
      continue;
    const s = sequences.get(e.name);
    if (!s || s.invalid) continue;
    const a = s.data;
    if (e.kind !== "ArrayWrite" || e.value === null || e.index >= a.length) {
      s.invalid = true;
      continue;
    }
    const i = e.index;
    if (s.active < 0) {
      if (a[i] === e.value) continue;
      if (i <= s.last || a[i - 1] !== e.value) {
        s.invalid = true;
        continue;
      }
      s.dir ||= Math.sign(e.value - a[i]);
      s.key = a[i];
      s.last = i;
      s.active = i;
    }
    if (i !== s.active) {
      s.invalid = true;
      continue;
    }
    if (e.value === s.key) {
      s.active = -1;
      s.passes++;
    } else if (i > 0 && a[i - 1] === e.value && (e.value - s.key) * s.dir > 0)
      s.active--;
    else s.invalid = true;
    a[i] = e.value;
  }
  for (const [name, s] of sequences) {
    if (
      !s.invalid &&
      s.passes >= 2 &&
      s.active < 0 &&
      s.data.every((v, i, a) => !i || (v - a[i - 1]) * s.dir >= 0)
    )
      return {
        name,
        mode: "bars",
        origin: "auto",
        fields: { method: "insertion" },
        reason:
          "隣の要素をずらして退避した値を挿入。複数の挿入と最終的な整列を確認",
      };
  }
}
// Infer an in-place adjacent swap insertion independently of loop syntax.
export function adjacentInsertion(events: Event[]): Binding | undefined {
  const candidates = new Map<
    string,
    {
      a: number[];
      last: number;
      cursor: number;
      runs: number;
      chain: number;
      dir: number;
      invalid: boolean;
    }
  >();
  for (const e of events) {
    if (e.kind === "ArrayCreated" && Array.isArray(e.value)) {
      candidates.set(e.name, {
        a: e.value.slice(),
        last: 0,
        cursor: -1,
        runs: 0,
        chain: 0,
        dir: 0,
        invalid: candidates.has(e.name),
      });
      continue;
    }
    if (
      e.kind !== "ArraySwap" &&
      e.kind !== "ArrayWrite" &&
      e.kind !== "ArrayRemove" &&
      e.kind !== "VariableChanged"
    )
      continue;
    const s = candidates.get(e.name);
    if (!s || s.invalid) continue;
    if (e.kind !== "ArraySwap" || Math.abs(e.left - e.right) !== 1) {
      s.invalid = true;
      continue;
    }
    const j = Math.max(e.left, e.right),
      a = s.a;
    if (j > s.last) {
      s.last = j;
      s.runs++;
    } else if (s.cursor !== j) {
      s.invalid = true;
      continue;
    } else s.chain++;
    s.dir ||= Math.sign(a[j - 1] - a[j]);
    if ((a[j - 1] - a[j]) * s.dir <= 0) s.invalid = true;
    [a[j], a[j - 1]] = [a[j - 1], a[j]];
    s.cursor = j - 1;
  }
  for (const [name, s] of candidates)
    if (
      !s.invalid &&
      s.runs >= 2 &&
      s.a.every((v, i, a) => !i || (v - a[i - 1]) * s.dir >= 0) &&
      s.chain >= 2
    )
      return {
        name,
        mode: "bars",
        origin: "auto",
        fields: { method: "insertion" },
        reason: "右へ開始点を進め、逆順の隣接要素を左へ連続交換して整列",
      };
}
