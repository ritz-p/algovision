import { weighted } from "../explore/explain";
import type { Event } from "../playback/types";
import { binding, modes, type Binding, type Mode } from "./model";

const priority: Record<Mode, number> = {
  linked: 6,
  chain: 6,
  trie: 6,
  record: 3,
  forest: 6,
  heap: 6,
  maze: 5,
  graph: 7,
  tree: 4,
  cells: 3,
  grid: 3,
  heat: 3,
  access: 3,
  queue: 2,
  stack: 2,
  list: 2,
  bars: 1,
};
export function infer(source: string, events: Event[]) {
  const explicit = binding(source);
  const byName = new Map<string, Binding>();
  const declared = new Set<string>();
  let primary: Binding | undefined;
  for (const e of events) {
    if (e.kind !== "ArrayCreated") continue;
    declared.add(e.name);
    if (!e.hint || !Object.hasOwn(modes, e.hint.mode)) continue;
    const view: Binding = {
      ...e.hint,
      name: e.name,
      mode: e.hint.mode as Mode,
      origin: "auto",
    };
    byName.set(e.name, view);
    if (
      !primary ||
      view.fields.algorithm ||
      (!primary.fields.algorithm &&
        priority[view.mode] > priority[primary.mode]) ||
      (view.mode === "grid" && view.fields.path && primary.mode === "grid")
    )
      primary = view;
  }
  if (
    !primary?.fields.algorithm &&
    primary?.mode !== "graph" &&
    primary?.mode !== "maze"
  ) {
    const candidate = weighted(events);
    if (candidate) {
      primary = candidate;
      byName.set(candidate.name, candidate);
    }
  }
  if (explicit && declared.has(explicit.name)) {
    primary = explicit;
    byName.set(primary.name, primary);
  }
  return { primary, byName };
}
