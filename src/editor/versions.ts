import { samples } from "../samples";
import { appendTab, keyOf, type Workspace } from "./workspace";

export type Revision = {
  name: string;
  key: string;
  source: string;
  input: string;
  breaks: number[];
  rule: string;
  disabled: boolean;
  at: number;
  closed: boolean;
};
export function checkpoints(before: Workspace, after: Workspace, at: number) {
  const out: Revision[] = [];
  const closed = before.tabs.filter(
    (t) => !after.tabs.some((a) => a.slot === t.slot),
  );
  for (const slot of [...samples.keys(), ...before.tabs.map((t) => t.slot)]) {
    const t = before.tabs.find((t) => t.slot === slot);
    const removed = closed.some((tab) => tab.slot === slot);
    if (
      !removed &&
      before.drafts[slot] === after.drafts[slot] &&
      before.inputs[slot] === after.inputs[slot]
    )
      continue;
    out.push({
      name: t?.name ?? samples[slot].file,
      key: keyOf(before, slot),
      source: before.drafts[slot],
      input: before.inputs[slot],
      breaks: before.breaks[slot],
      rule: before.rules[slot],
      disabled: !!before.disabledRules[slot],
      at,
      closed: removed,
    });
  }
  return out;
}
export function restoreCopy(w: Workspace, v: Revision, id: string) {
  const next = appendTab(
    w,
    { name: v.name.replace(/\.rs$/i, "") + "-復元.rs", id },
    "",
    v.input,
    [...v.breaks],
  );
  const i = next.tabs.at(-1)!.slot;
  next.drafts[i] = v.source;
  next.rules[i] = v.rule;
  next.disabledRules[i] = v.disabled;
  return next;
}
