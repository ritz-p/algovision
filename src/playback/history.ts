import { indexCalls } from "./calls";
import {
  sequenceType,
  minCharPairHeap,
  decodeValue,
  weightedRows,
  type Event,
  type State,
  type Variable,
} from "./types";

export const initial = (): State => ({
  calls: [],
  vars: [],
  comparisons: 0,
  swaps: 0,
  reads: 0,
  writes: 0,
  outputs: [],
});
const copy = (s: State): State => ({
  ...s,
  calls: s.calls.slice(),
  vars: s.vars.slice(),
  outputs: s.outputs.slice(),
});
function swap<T>(a: T[], i: number, j: number) {
  const b = a.slice();
  [b[i], b[j]] = [b[j], b[i]];
  return b;
}
// Mutate only the private working state. All values shared by checkpoints are immutable.
export function apply(s: State, e: Event) {
  switch (e.kind) {
    case "FunctionEntered":
      for (const [index, arg] of (e.flow?.args ?? []).entries()) {
        if (!arg.moved) continue;
        const [name, scope] = arg.moved;
        s.vars = s.vars.map((v) =>
          v.scope === scope && v.name === name
            ? { ...v, movedTo: e.args[index][0] }
            : v,
        );
      }
      s.calls.push({ entry: e, caller: s.vars });
      s.vars = e.args.map(([name, raw], arg) => {
        const { value, cols } = decodeValue(raw);
        const source = e.flow?.args?.[arg];
        return {
          cols,
          rowOffsets: source?.row_offsets,
          arg,
          cells: Array.isArray(value)
            ? value.map((_, index) => ({ step: e.step, arg, index }))
            : undefined,
          scope: e.id,
          name,
          value,
          changed: e.step,
          type:
            source?.kind ??
            (Array.isArray(value)
              ? cols
                ? value.length / cols + " × " + cols
                : "Vec<int>"
              : typeof value === "number"
                ? "int"
                : typeof value === "string"
                  ? variantType(value)
                  : "bool"),
          keys: Array.isArray(value) ? value.map((_, i) => i) : undefined,
        };
      });
      break;
    case "FunctionReturned": {
      const saved = s.calls.pop();
      if (!saved || saved.entry.id !== e.id)
        throw new Error("呼び出しの対応が不正です");
      s.vars = saved.caller.slice();
      break;
    }
    case "VariableDeclared":
    case "ArrayCreated": {
      if (e.flow?.moved) {
        const [name, scope] = e.flow.moved;
        const i = s.vars.findIndex((v) => v.name === name && v.scope === scope);
        if (i >= 0) s.vars[i] = { ...s.vars[i], movedTo: e.name };
      }
      const { value, cols } = decodeValue(e.value);
      const type =
        optionType(e.layout) ||
        (e.kind === "ArrayCreated" && e.hint?.fields.kind) ||
        (cols && Array.isArray(value)
          ? value.length / cols + " × " + cols
          : e.kind === "ArrayCreated"
            ? e.fixed
              ? "[int; " + (value as number[]).length + "]"
              : "Vec<int>"
            : typeof e.value === "boolean"
              ? "bool"
              : typeof value === "string"
                ? variantType(value)
                : "int");
      // A new let or input! hides the old binding only in the current block.
      const old = s.vars.findIndex(
        (v) => v.scope === e.scope && v.name === e.name,
      );
      if (old >= 0) s.vars.splice(old, 1);
      s.vars.push({
        scope: e.scope,
        name: e.name,
        value,
        cols,
        rowOffsets:
          !cols &&
          e.kind === "ArrayCreated" &&
          [
            "Vec<String>",
            "Vec<Vec<int>>",
            "Vec<Vec<char>>",
            "Vec<Vec<bool>>",
            weightedRows,
          ].includes(type)
            ? e.hint?.fields.labels.split(",").map(Number)
            : undefined,
        cells: Array.isArray(value)
          ? value.map((_, index) => ({ step: e.step, index }))
          : undefined,
        type,
        keys: Array.isArray(value) ? value.map((_, i) => i) : undefined,
        changed: e.step,
      });
      break;
    }
    case "ScopeExited":
      s.vars = s.vars.filter((v) => v.scope !== e.scope);
      break;
    case "VariableChanged":
    case "ArrayRemove":
    case "ArrayWrite":
    case "ArraySwap": {
      // An entry alias may still refer to a map hidden by an inner let.
      const scoped =
        e.kind === "VariableChanged"
          ? s.vars.findLastIndex(
              (v) => v.name === e.name && v.scope === e.scope,
            )
          : -1;
      const idx =
        scoped >= 0 ? scoped : s.vars.findLastIndex((v) => v.name === e.name);
      const old = s.vars[idx];
      if (!old) throw new Error("変数の宣言が履歴にありません");
      const next: Variable = {
        ...old,
        previous: old.value,
        previousRowOffsets: old.rowOffsets,
        previousCols: old.cols,
        changed: e.step,
        arg: undefined,
      };
      if (e.kind === "VariableChanged") {
        const { value, cols } = decodeValue(e.value);
        next.value = value;
        if (cols !== undefined) next.cols = cols;
        next.movedTo = undefined;
        next.type = optionType(e.layout) ?? sequenceType(e.layout) ?? next.type;
        if (sequenceType(e.layout)) next.cols = undefined;
        if (e.layout === "chars") next.type = "Vec<char>";
        if (e.layout === "bool") next.type = "Vec<bool>";
        if (e.layout === "boolRows") next.type = "Vec<Vec<bool>>";
        if (e.layout === "charRows") next.type = "Vec<Vec<char>>";
        if (e.layout === "weighted") next.type = weightedRows;
        if (e.layout === "minCharPairs") next.type = minCharPairHeap;
        if (e.layout === "firstReversePairs")
          next.type = "BinaryHeap<(Reverse<int>,int)>";
        if (e.layout === "minPairs")
          next.type = "BinaryHeap<Reverse<(int,int)>>";
        if (e.row_offsets) {
          next.rowOffsets = e.row_offsets;
          next.cols = undefined;
          if (!e.layout && next.type !== "Vec<String>")
            next.type = "Vec<Vec<int>>";
        } else if (!Array.isArray(value)) {
          next.rowOffsets = undefined;
          next.cols = undefined;
        }
        if (Array.isArray(value)) {
          next.cells = value.map((_, index) => ({ step: e.step, index }));
          next.keys = value.map((_, i) => i);
        }
        s.writes++;
      } else if (Array.isArray(old.value) && old.keys) {
        if (e.kind === "ArrayWrite" && !old.value.length) {
          if (e.layout === "chars") next.type = "Vec<char>";
          if (e.layout === "bool") next.type = "Vec<bool>";
        }
        const cells = (next.cells = old.cells?.slice() ?? []);
        if (e.kind === "ArraySwap") {
          for (const index of [e.left, e.right])
            cells[index] = { step: e.step, index };
          next.value = swap(old.value, e.left, e.right);
          next.keys = swap(old.keys, e.left, e.right);
          s.swaps++;
        } else {
          const a = old.value.slice(),
            k =
              e.kind === "ArrayWrite" &&
              e.value !== null &&
              e.index < old.keys.length
                ? old.keys
                : old.keys.slice();
          if (e.kind === "ArrayRemove") {
            cells.splice(e.index, 1);
            a.splice(e.index, 1);
            k.splice(e.index, 1);
          } else if (e.value === null) {
            cells.pop();
            a.pop();
            k.pop();
          } else {
            cells[e.index] = { step: e.step, index: e.index };
            a[e.index] = e.value;
            if (e.index === k.length) k.push(-e.step);
          }
          next.value = a;
          next.keys = k;
          s.writes++;
        }
      }
      s.vars[idx] = next;
      break;
    }
    case "ArrayRead":
      s.reads++;
      break;
    case "Comparison":
      if (e.left || e.right) s.comparisons++;
      break;
    case "Output":
      s.outputs.push(e.step - 1);
      break;
  }
}
// A batch never escapes between checkpoints. Alternate two private buffers
// so the last two versions survive, without cloning every intermediate write.
export class ReplayBatch {
  // Index buffers by binding identity so interleaving a[i] and b[i] doesn't
  // force full copies of both arrays on every write. Never retain dead scopes.
  private owned = new WeakMap<
    Variable,
    { changed: number; spare?: number[] }
  >();
  apply(s: State, e: Event) {
    if (e.kind !== "ArrayWrite" || e.value === null) {
      apply(s, e);
      return;
    }
    const index = s.vars.findLastIndex((v) => v.name === e.name),
      old = s.vars[index];
    if (
      !old ||
      !Array.isArray(old.value) ||
      !old.cells ||
      e.index >= old.value.length
    ) {
      this.release();
      apply(s, e);
      return;
    }
    const buffers = this.owned.get(old);
    if (!buffers) {
      apply(s, e);
      this.owned.set(s.vars[index], { changed: e.index });
    } else {
      const next = buffers.spare ?? old.value.slice();
      next[buffers.changed] = old.value[buffers.changed];
      next[e.index] = e.value;
      buffers.spare = old.value;
      old.previous = old.value;
      old.value = next;
      old.changed = e.step;
      old.cells[e.index] = { step: e.step, index: e.index };
      s.writes++;
      buffers.changed = e.index;
    }
  }
  release() {
    this.owned = new WeakMap();
  }
}
export class History {
  private checkpoints = new Map<number, State>();
  private readonly interval: number;
  // Short replay blocks for reverse stepping. Pin only eight evenly spaced states.
  private readonly stride = 64;
  private replays = 0;
  get replayedEvents() {
    return this.replays;
  }
  private readonly recent = new Map<number, State>();
  private readonly outputSteps: number[] = [];
  private remember(step: number, s: State) {
    // Consecutive windows share one output index. Only materialize the prefix on seek.
    const snapshot = copy({ ...s, outputs: [] });
    if (step % (this.stride * this.interval) === 0)
      this.checkpoints.set(step, snapshot);
    else {
      this.recent.set(step, snapshot);
      if (this.recent.size > 6)
        this.recent.delete(this.recent.keys().next().value!);
    }
  }
  get checkpointCount() {
    return this.checkpoints.size + this.recent.size;
  }
  // Reuse a forward cursor for playback. Checkpoints remain authoritative on rewind.
  private cursor?: { pos: number; state: State };
  private lines = new Map<number, Event[]>();
  onLine(line: number) {
    return this.lines.get(line) ?? [];
  }
  readonly tree: ReturnType<typeof indexCalls>;
  constructor(readonly events: Event[]) {
    this.interval = Math.max(16, Math.ceil(events.length / (8 * this.stride)));
    this.tree = indexCalls(events);
    const state = initial();
    const batch = new ReplayBatch();
    this.checkpoints.set(0, copy(state));
    events.forEach((e, i) => {
      if (e.kind !== "LineExecuted") {
        let group = this.lines.get(e.line);
        if (!group) {
          group = [];
          this.lines.set(e.line, group);
        }
        group.push(e);
      }
      batch.apply(state, e);
      if (e.kind === "Output") this.outputSteps.push(i);
      if ((i + 1) % (this.stride * this.interval) === 0) {
        this.remember(i + 1, state);
        batch.release();
      }
    });
  }
  at(step: number) {
    const pos = Math.min(
      this.events.length,
      Math.max(0, Math.trunc(step) || 0),
    );
    let start = pos - (pos % this.interval);
    while (!this.checkpoints.has(start) && !this.recent.has(start))
      start -= this.interval;
    const prev = this.cursor;
    let state: State;
    if (prev && prev.pos >= start && prev.pos <= pos) {
      start = prev.pos;
      state = prev.state;
    } else {
      state = copy((this.recent.get(start) ?? this.checkpoints.get(start))!);
      for (const index of this.outputSteps) {
        if (index >= start) break;
        state.outputs.push(index);
      }
    }
    this.replays += pos - start;
    const batch = pos - start > 1 ? new ReplayBatch() : undefined;
    for (let i = start; i < pos; i++) {
      if (batch) batch.apply(state, this.events[i]);
      else apply(state, this.events[i]);
      if ((i + 1) % this.interval === 0) {
        this.remember(i + 1, state);
        batch?.release();
      }
    }
    this.cursor = { pos, state };
    return copy(state);
  }
  line(step: number, dir: number) {
    const line = this.events[step - 1]?.line;
    let n = step + dir;
    while (n > 0 && n <= this.events.length && this.events[n - 1].line === line)
      n += dir;
    if (dir < 0)
      while (n > 1 && this.events[n - 2].line === this.events[n - 1].line) n--;
    return Math.max(0, Math.min(n, this.events.length));
  }
}
export function duration(event: Event | undefined, speed: number) {
  if (!speed) return 0;
  const ms =
    event?.kind === "FunctionEntered" || event?.kind === "FunctionReturned"
      ? 720
      : event?.kind === "ArraySwap"
        ? 620
        : event?.kind === "Comparison"
          ? 560
          : event?.kind === "ArrayWrite" || event?.kind === "ArrayRemove"
            ? 400
            : event?.kind === "ArrayRead"
              ? 180
              : 85;
  return ms / speed;
}
function optionType(layout: Event["layout"]) {
  if (layout === "charOption") return "Option<char>";
  if (layout === "refCharOption") return "Option<&char>";
}
function variantType(v: string) {
  if (/^-?\d+$/.test(v)) return "int";
  if (/^-?\d+(?:\.\d+)?(?:e[+-]?\d+)?$/i.test(v)) return "f64";
  if (v.startsWith('"')) return "String";
  if (v.startsWith("'")) return "char";
  return /^(Some|None)/.test(v) ? "Option<int>" : "Result<int,int>";
}
