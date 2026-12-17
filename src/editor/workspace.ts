import { samples, scratch } from "../samples";

export type FileRef = {
  id: string;
  name: string;
  handle?: FileSystemFileHandle;
};
export type Tab = FileRef & {
  slot: number;
  saved: string;
  crlf: boolean;
  bom: boolean;
};
export type Workspace = {
  tabs: Tab[];
  recent: FileRef[];
  sample: number;
  drafts: string[];
  inputs: string[];
  breaks: number[][];
  rules: string[];
  disabledRules: boolean[];
  mode: "学習" | "デバッグ";
};
export function initialWorkspace(): Workspace {
  return {
    sample: 0,
    mode: "学習",
    tabs: [],
    recent: [],
    drafts: samples.map((s) => s.source),
    inputs: samples.map(() => ""),
    breaks: samples.map(() => []),
    rules: samples.map(() => ""),
    disabledRules: samples.map(() => false),
  };
}
export function keyOf(w: Workspace, slot: number) {
  return samples[slot]?.file ?? w.tabs.find((t) => t.slot === slot)!.id;
}
export function snapshot(w: Workspace) {
  const entries = [...samples.keys(), ...w.tabs.map((t) => t.slot)].flatMap(
    (i) => {
      const draft =
        w.drafts[i] === samples[i]?.source ? undefined : w.drafts[i];
      return draft === undefined &&
        !w.inputs[i] &&
        !w.breaks[i].length &&
        !w.rules[i]
        ? []
        : [
            {
              key: keyOf(w, i),
              draft,
              input: w.inputs[i],
              breaks: w.breaks[i],
              rule: w.rules[i],
              disabled: w.disabledRules[i],
            },
          ];
    },
  );
  return {
    version: 1,
    entries,
    tabs: w.tabs,
    recent: w.recent,
    active: keyOf(w, w.sample),
    mode: w.mode,
  };
}
export function restoreWorkspace(data?: ReturnType<typeof snapshot>) {
  const w = initialWorkspace();
  if (!data) return w;
  if (
    data.version !== 1 ||
    !Array.isArray(data.tabs) ||
    !Array.isArray(data.recent) ||
    !Array.isArray(data.entries) ||
    data.tabs.some(
      (t) =>
        !t ||
        typeof t.id !== "string" ||
        typeof t.name !== "string" ||
        typeof t.saved !== "string",
    ) ||
    data.recent.some(
      (t) => !t || typeof t.name !== "string" || typeof t.id !== "string",
    )
  )
    throw Error("作業データの形式が異なります");
  w.mode = data.mode === "デバッグ" ? "デバッグ" : "学習";
  w.recent = data.recent;
  w.tabs = data.tabs.map((t, i) => ({ ...t, slot: scratch + 1 + i }));
  const byKey = new Map(data.entries.map((e) => [e.key, e]));
  for (const i of [...samples.keys(), ...w.tabs.map((t) => t.slot)]) {
    const key = keyOf(w, i),
      e = byKey.get(key);
    if (key === data.active) w.sample = i;
    if (!e && samples[i]) continue;
    if (
      !e ||
      typeof e.rule !== "string" ||
      typeof e.input !== "string" ||
      !Array.isArray(e.breaks) ||
      typeof (e.draft ?? samples[i]?.source) !== "string"
    )
      throw Error("下書きを復元できません");
    w.drafts[i] = e.draft ?? samples[i].source;
    w.inputs[i] = e.input;
    w.breaks[i] = e.breaks;
    w.rules[i] = e.rule;
    w.disabledRules[i] = e.disabled;
  }
  return w;
}
export function withRecent(w: Workspace, { id, name, handle }: FileRef) {
  return handle
    ? [{ id, name, handle }, ...w.recent.filter((f) => f.id !== id)].slice(
        0,
        10,
      )
    : w.recent;
}
export function appendTab(
  w: Workspace,
  ref: FileRef,
  text: string,
  stdin = "",
  lines: number[] = [],
) {
  const slot = w.drafts.length;
  const tab = {
    ...ref,
    slot,
    saved: text.replace(/\r\n?/g, "\n").replace(/^\uFEFF/, ""),
    crlf: text.includes("\r\n"),
    bom: text.startsWith("\uFEFF"),
  };
  return {
    tabs: [...w.tabs, tab],
    recent: withRecent(w, tab),
    drafts: [...w.drafts, tab.saved],
    inputs: [...w.inputs, stdin],
    breaks: [...w.breaks, lines],
    rules: [...w.rules, ""],
    disabledRules: [...w.disabledRules, false],
    mode: "デバッグ" as const,
  };
}
export function encodeSource(tab: Tab, source: string) {
  return (
    (tab.bom ? "\uFEFF" : "") +
    (tab.crlf ? source.replace(/\r?\n/g, "\r\n") : source)
  );
}
export async function readRust(handle: FileSystemFileHandle) {
  const file = await handle.getFile();
  if (!/\.rs$/i.test(file.name) || file.size > 1024 * 1024)
    throw Error("1 MiB 以下の .rs を選んでください");
  return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
    await file.arrayBuffer(),
  );
}
export async function writeRust(
  handle: FileSystemFileHandle,
  text: string,
  previous?: string,
) {
  if (!/\.rs$/i.test(handle.name)) throw Error("拡張子 .rs を指定してください");
  if (new TextEncoder().encode(text).length > 1024 * 1024)
    throw Error("保存できるソースは 1 MiB までです");
  if (previous !== undefined && (await readRust(handle)) !== previous)
    throw Error("外部で変更されています。別名で保存してください");
  const writer = await handle.createWritable();
  await writer.write(text);
  await writer.close();
}
