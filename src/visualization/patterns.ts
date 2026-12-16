import type { Binding, Mode } from "./model";
import type { Event } from "../playback/types";
import { samples } from "../samples";

// Match the operation sequence, independent of spelling, layout and input literals.
// Resolve each variable to its actual runtime binding. Fall back on any mismatch.
const diagrams: Record<string, [string, Mode]> = {
  condense: ["edges", "graph"],
  twosat: ["edges", "graph"],
  lcp: ["sa", "cells"],
  jumpdp: ["dp", "cells"],
  sos: ["sums", "cells"],
  cht: ["dp", "cells"],
  divide_dp: ["dp", "grid"],
  egcd: ["rem", "cells"],
  miller: ["bases", "cells"],
  rho: ["slow", "cells"],
  ntt: ["a", "cells"],
  linkcut: ["parent", "tree"],
  diameter: ["edges", "graph"],
  centroid: ["edges", "graph"],
  offline: ["edges", "grid"],
  fibheap: ["keys", "tree"],
  pairheap: ["keys", "tree"],
  intervaltree: ["ranges", "grid"],
  profile: ["dp", "grid"],
  recover: ["dp", "grid"],
  chancegame: ["dp", "grid"],
  zsearch: ["text", "cells"],
  myers: ["a", "cells"],
  wildcard: ["dp", "grid"],
  karatsuba: ["parts", "cells"],
  rankmat: ["a", "grid"],
  congruence: ["a", "grid"],
  idastar: ["edges", "graph"],
  beam: ["edges", "graph"],
  mcts: ["reward", "tree"],
  hungarian: ["cost", "grid"],
  arborescence: ["edges", "graph"],
  stable: ["pref", "grid"],
  tarjan: ["edges", "graph"],
  dominators: ["edges", "graph"],
  blossom: ["edges", "graph"],
  sqrtblocks: ["data", "bars"],
  mo: ["data", "cells"],
  kth: ["data", "cells"],
  distances: ["parent", "tree"],
  probability: ["ways", "grid"],
  expected: ["num", "cells"],
  runs: ["text", "cells"],
  lyndon: ["text", "cells"],
  rotation: ["text", "cells"],
  determinant: ["a", "grid"],
  generalcrt: ["mods", "cells"],
  minimax: ["score", "tree"],
  calipers: ["points", "grid"],
  halfplanes: ["planes", "grid"],
  inside: ["points", "grid"],
  independent: ["edges", "graph"],
  mst_edges: ["edges", "grid"],
  mincut: ["cap", "graph"],
  beats: ["peak", "cells"],
  lichao: ["tree", "tree"],
  xortrie: ["child", "grid"],
  bwt: ["text", "cells"],
  fmindex: ["text", "cells"],
  sais: ["text", "cells"],
  jordan: ["a", "grid"],
  dlog: ["baby", "cells"],
  primitive: ["orders", "cells"],
  edmonds: ["res", "grid"],
  push_relabel: ["res", "grid"],
  yen: ["edge", "graph"],
  splay: ["key", "linked"],
  bplus: ["leaves", "grid"],
  wavelet: ["bits", "grid"],
  persistent_uf: ["parent", "grid"],
  rabin: ["text", "cells"],
  suffix_tree: ["parent", "tree"],
  pal_tree: ["link", "tree"],
  digit_sum: ["dp", "grid"],
  bitset: ["rows", "grid"],
  reroot: ["parent", "tree"],
  knuth: ["dp", "grid"],
  delaunay: ["points", "grid"],
  voronoi: ["points", "grid"],
  sweep: ["segments", "grid"],
  johnson: ["dist", "grid"],
  bidir: ["edge", "graph"],
  hopcroft: ["edge", "grid"],
  persistent: ["sum", "cells"],
  sparse: ["table", "grid"],
  skiplist: ["next", "grid"],
  boyer: ["text", "cells"],
  automaton: ["go", "grid"],
  edit_distance: ["dp", "grid"],
  matrix_power: ["base", "cells"],
  crt: ["mods", "cells"],
  gauss: ["a", "grid"],
  cuts: ["edge", "graph"],
  euler: ["edge", "graph"],
  zero_one: ["edge", "graph"],
  treap: ["key", "linked"],
  hld: ["parent", "tree"],
  btree: ["keys", "grid"],
  interval: ["dp", "grid"],
  digits: ["dp", "grid"],
  treedp: ["parent", "tree"],
  gcd: ["remainders", "cells"],
  sieve: ["prime", "cells"],
  power: ["powers", "cells"],
  fft: ["real", "cells"],
  subset: ["choice", "cells"],
  queens: ["pos", "cells"],
  sudoku: ["board", "grid"],
  radix: ["data", "bars"],
  counting: ["data", "bars"],
  shell: ["data", "bars"],
};
export const titles: Record<string, string> = Object.fromEntries(
  samples
    .filter((x) => Object.hasOwn(diagrams, x.file.slice(0, -3)))
    .map((x) => [x.file.slice(0, -3), x.name.split("（")[0]]),
);
// Each function has its own bindings. Only main has editable input literals.
// In helpers even a numeric constant can change the operation being rendered.
function signature(body: string, params = "") {
  const names = new Map<string, number>();
  for (const m of params.matchAll(/\b(\w+)\s*:(?!:)/g))
    names.set(m[1], names.size);
  for (const m of body.matchAll(
    /\b(?:let\s+(?:mut\s+)?|for\s+|Some\s*\(\s*)(\w+)/g,
  ))
    if (!names.has(m[1])) names.set(m[1], names.size);
  const key = (body.match(/[a-zA-Z_]\w*|\d+|[^\s]/g) ?? [])
    .map((t) => (names.has(t) ? "$" + names.get(t) : t))
    .join(" ");
  return { key, names: [...names.keys()] };
}

function structure(source: string) {
  const clean = source.replace(
    /\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"/g,
    " ",
  );
  const locals = new Map<string, string[]>();
  const helpers = new Map<string, string>();
  let main: string | undefined;
  const functions = /\bfn\s+(\w+)\s*\(([^()]*)\)\s*(?:->\s*[^{};]+)?\{/g;
  // Match the bounded Rust subset's top-level functions in either order.
  for (let fn; (fn = functions.exec(clean));) {
    const start = functions.lastIndex;
    let depth = 1,
      end = start;
    for (; depth && end < clean.length; end++) {
      if (clean[end] === "{") depth++;
      if (clean[end] === "}") depth--;
    }
    if (depth) return;
    functions.lastIndex = end;
    if (fn[1] === "main") main = clean.slice(start, end);
    else {
      const helper = signature(clean.slice(fn.index, end), fn[2]);
      helpers.set(fn[1], helper.key);
      locals.set(fn[1], helper.names);
    }
  }
  if (!main) return;
  const body = main
    .replace(
      /(\blet\s+(?:mut\s+)?\w+\s*=\s*vec\s*!\s*)\[[\d\s,\[\]-]+\]\s*;/g,
      "$1[];",
    )
    .replace(/(\blet\s+(?:mut\s+)?[\w]+\s*=\s*)\[[\d\s,\[\]-]+\]\s*;/g, "$1[];")
    .replace(/(\blet\s+(?:mut\s+)?\w+\s*=\s*)-?\d+\s*;/g, "$1#;");
  return { ...signature(body), helpers, locals };
}
const patterns = new Map(
  Object.entries(diagrams).map(([id, [role, mode]]) => {
    const template = structure(
      samples.find((s) => s.file === id + ".rs")!.source,
    )!;
    return [
      template.key,
      {
        id,
        role,
        mode,
        names: template.names,
        helpers: template.helpers,
        locals: template.locals,
      },
    ];
  }),
);
export function diagram(source: string, events: Event[]): Binding | undefined {
  const shape = structure(source);
  if (!shape) return;
  const hit = patterns.get(shape.key);
  if (!hit || shape.names.length !== hit.names.length) return;
  for (const [name, key] of hit.helpers)
    if (shape.helpers.get(name) !== key) return;
  const fields: Record<string, string> = Object.fromEntries(
    hit.names.map((r, i) => [r, shape.names[i]]),
  );
  if (hit.id === "sais")
    for (const [fn, names] of hit.locals)
      names.forEach(
        (k, i) => (fields[fn + "." + k] = shape.locals.get(fn)![i]),
      );
  const name = fields[hit.role];
  if (!events.some((e) => e.kind === "ArrayCreated" && e.name === name)) return;
  return {
    name,
    mode: hit.mode,
    origin: "auto",
    fields: { ...fields, atlas: hit.id, algorithm: hit.id },
    reason:
      titles[hit.id] +
      " の演算と変数の対応が一致。実行時に " +
      name +
      " の作成を確認",
  };
}

// Follow ordered passes inside each invocation. A single comparison returned by
// a helper can use two elements read at the call site, under different names.
export function sweeps(events: Event[]) {
  type Run = {
    prev: number;
    rises: number;
    passes: number;
    swaps: number;
    invalid: boolean;
    pending: boolean;
  };
  type Entry = Extract<Event, { kind: "FunctionEntered" }>;
  const frame = (fn: string, entry?: Entry) => ({
    fn,
    entry,
    runs: new Map<string, Run>(),
    comparisons: [] as Extract<Event, { kind: "Comparison" }>[],
  });
  const stack = [frame("main")],
    found = new Map<string, Set<string>>();
  function finish(f: ReturnType<typeof frame>) {
    for (const [name, r] of f.runs)
      if (!r.invalid && r.rises >= 2 && r.passes && r.swaps) {
        const names = found.get(f.fn) ?? new Set<string>();
        names.add(name);
        found.set(f.fn, names);
      }
  }
  function compare(name: string, a: number, b: number, result: boolean) {
    const runs = stack.at(-1)!.runs;
    const r = runs.get(name) ?? {
      prev: -1,
      rises: 0,
      passes: 0,
      swaps: 0,
      invalid: false,
      pending: false,
    };
    runs.set(name, r);
    const i = Math.min(a, b);
    if (Math.abs(a - b) !== 1) r.invalid = true;
    if (i === r.prev + 1 && r.prev >= 0) r.rises++;
    else if (i === 0 && r.prev > 0) r.passes++;
    else if (r.prev >= 0) r.invalid = true;
    r.prev = i;
    r.pending = result;
  }
  for (const e of events) {
    const f = stack.at(-1)!;
    if (e.kind === "FunctionEntered") stack.push(frame(e.function, e));
    if (e.kind === "FunctionReturned") {
      finish(f);
      stack.pop();
      const c = f.comparisons[0],
        entry = f.entry;
      if (
        !entry ||
        f.comparisons.length !== 1 ||
        c.result !== e.result ||
        c.flow?.inputs.length !== 2
      )
        continue;
      const [l, r] = c.flow.inputs.map((o) => {
        if (o.step !== entry.step || o.arg === undefined) return;
        const arg = entry.flow?.args?.[o.arg];
        const reads = arg?.inputs
          .map((t) => events[t.step - 1])
          .filter((t) => t.kind === "ArrayRead");
        if (reads?.length === 1) return reads[0];
      });
      if (l && r && l.name === r.name && l.value === c.lhs && r.value === c.rhs)
        compare(l.name, l.index, r.index, c.result);
    }
    if (e.kind === "Comparison" && ["<", ">"].includes(e.op)) {
      if (f.entry && f.comparisons.length < 2) f.comparisons.push(e);
      if (e.left && e.right && e.left.name === e.right.name)
        compare(e.left.name, e.left.index, e.right.index, e.result);
    }
    if (e.kind === "ArraySwap") {
      const r = f.runs.get(e.name);
      if (r) {
        if (
          !r.pending ||
          Math.min(e.left, e.right) !== r.prev ||
          Math.abs(e.left - e.right) !== 1
        )
          r.invalid = true;
        r.pending = false;
        r.swaps++;
      }
    }
  }
  finish(stack[0]);
  return found;
}
