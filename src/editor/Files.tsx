import { useEffect, useRef, useState } from "react";
import { FilePlus2, FolderOpen, Save, SaveAll, X, History } from "lucide-react";
import { samples, scratch } from "../samples";
import { useSession } from "../store";
import {
  appendTab,
  encodeSource,
  readRust,
  withRecent,
  writeRust,
  type Tab,
  type FileRef,
} from "./workspace";
import "./files.css";

type Picker = typeof window & {
  showOpenFilePicker?: (options: object) => Promise<FileSystemFileHandle[]>;
  showSaveFilePicker?: (options: object) => Promise<FileSystemFileHandle>;
};
const picker = window as Picker;
const types = [{ description: "Rust", accept: { "text/plain": [".rs"] } }];
const state = useSession.getState;
function activate(slot: number) {
  useSession.setState({ mode: "デバッグ" });
  state().load(slot);
}
function add(ref: FileRef, text: string, stdin = "", breaks: number[] = []) {
  const s = state();
  const patch = appendTab(s, ref, text, stdin, breaks);
  useSession.setState(patch);
  activate(patch.tabs.at(-1)!.slot);
}
async function matches(handle: FileSystemFileHandle) {
  const s = state();
  for (const file of [...s.tabs, ...s.recent]) {
    if (file.handle && (await handle.isSameEntry(file.handle))) return file;
  }
}
async function grant(handle: FileSystemFileHandle, mode: "read" | "readwrite") {
  const h = handle as FileSystemFileHandle & {
    requestPermission?: (opts: { mode: string }) => Promise<string>;
  };
  if (
    h.requestPermission &&
    (await h.requestPermission({ mode })) !== "granted"
  )
    throw Error("ファイルのアクセスが許可されませんでした");
}
async function openFile(recent?: FileRef) {
  const handle =
    recent?.handle ?? (await picker.showOpenFilePicker!({ types }))[0];
  await grant(handle, "read");
  const known = await matches(handle);
  const tab = state().tabs.find((t) => t.id === known?.id);
  if (tab) {
    activate(tab.slot);
    return;
  }
  const text = await readRust(handle);
  add(
    { id: known?.id ?? crypto.randomUUID(), name: handle.name, handle },
    text,
  );
}
function closeTab(t: Tab) {
  const s = state();
  if (
    s.drafts[t.slot] !== t.saved &&
    !confirm(t.name + " の未保存の編集を破棄して閉じますか？")
  )
    return;
  const tabs = s.tabs.filter((other) => other !== t);
  if (s.sample === t.slot) activate(tabs.at(-1)?.slot ?? scratch);
  const clear = <T,>(a: T[], empty: T) =>
    a.map((v, i) => (i === t.slot ? empty : v));
  useSession.setState({
    tabs,
    drafts: clear(s.drafts, ""),
    inputs: clear(s.inputs, ""),
    breaks: clear(s.breaks, []),
    rules: clear(s.rules, ""),
  });
}
async function save(as: boolean) {
  const s = state(),
    slot = s.sample,
    t = s.tabs.find((t) => t.slot === slot);
  const text = t ? encodeSource(t, s.source) : s.source;
  const name = t?.name ?? samples[slot].file;
  if (!picker.showSaveFilePicker) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    return;
  }
  const handle =
    (!as && t?.handle) ||
    (await picker.showSaveFilePicker({ types, suggestedName: name }));
  await grant(handle, "readwrite");
  const known = await matches(handle);
  if (
    state().tabs.some((other) => other.id === known?.id && other.slot !== slot)
  )
    throw Error("保存先は別のタブで開いています");
  const same = t?.handle && (await handle.isSameEntry(t.handle));
  await writeRust(handle, text, same ? t?.diskText : undefined);
  const ref = {
    handle,
    name: handle.name,
    id: same
      ? t!.id
      : (known?.id ?? (!t?.handle ? t?.id : undefined) ?? crypto.randomUUID()),
  };
  if (!t) {
    add(ref, text, s.inputs[slot], s.breaks[slot]);
  } else {
    useSession.setState((w) => ({
      tabs: w.tabs.map((other) =>
        other === t ? { ...t, ...ref, saved: s.source, diskText: text } : other,
      ),
      recent: withRecent(w, ref),
    }));
  }
}
export function Files() {
  const { sample, tabs, recent, storageError, mode, drafts } = useSession();
  const input = useRef<HTMLInputElement>(null),
    list = useRef<HTMLDialogElement>(null);
  const active = useRef<HTMLButtonElement>(null);
  const [error, warn] = useState(""),
    [pending, setPending] = useState(false);
  const lock = useRef(false);
  function task(action: () => Promise<void>) {
    if (lock.current) return;
    lock.current = true;
    setPending(true);
    warn("");
    action()
      .catch((e) => {
        if (e?.name !== "AbortError") warn(String(e?.message ?? e));
      })
      .finally(() => {
        lock.current = false;
        setPending(false);
      });
  }
  function open() {
    if (picker.showOpenFilePicker) task(() => openFile());
    else input.current?.click();
  }
  function create() {
    add(
      {
        id: crypto.randomUUID(),
        name: "untitled-" + (state().drafts.length - scratch) + ".rs",
      },
      samples[scratch].source,
    );
  }
  useEffect(() => {
    function keys(e: KeyboardEvent) {
      if (
        !e.ctrlKey ||
        e.altKey ||
        state().comparing ||
        document.querySelector("dialog[open]")
      )
        return;
      const key = e.key.toLowerCase();
      if (!["s", "o", "n"].includes(key)) return;
      e.preventDefault();
      e.stopPropagation();
      if (lock.current) return;
      if (key === "s") task(() => save(e.shiftKey));
      else if (key === "o") open();
      else create();
    }
    window.addEventListener("keydown", keys, true);
    return () => window.removeEventListener("keydown", keys, true);
  }, []);
  useEffect(() => {
    active.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [sample, mode]);
  return (
    <>
      {(error || storageError) && (
        <div role="alert" className="file-error">
          {error || storageError}
          {error && <button onClick={() => warn("")}>閉じる</button>}
        </div>
      )}
      <div className="files" hidden={mode === "学習" && !tabs.length}>
        <button title="新規タブ (Ctrl+N)" disabled={pending} onClick={create}>
          <FilePlus2 size={15} />
        </button>
        <button
          title="Rust ファイルを開く (Ctrl+O)"
          disabled={pending}
          onClick={open}
        >
          <FolderOpen size={16} />
        </button>
        <input
          ref={input}
          type="file"
          hidden
          accept=".rs"
          onChange={(e) => {
            const f = e.target.files?.[0];
            e.target.value = "";
            if (f)
              task(async () => {
                if (f.size > 1048576 || !/\.rs$/i.test(f.name))
                  throw Error("1 MiB 以下の .rs を選んでください");
                add(
                  { name: f.name, id: crypto.randomUUID() },
                  new TextDecoder("utf-8", {
                    fatal: true,
                    ignoreBOM: true,
                  }).decode(await f.arrayBuffer()),
                );
              });
          }}
        />
        <button
          title="保存 (Ctrl+S)"
          disabled={pending}
          onClick={() => task(() => save(false))}
        >
          <Save size={15} />
        </button>
        <button
          title="名前を付けて保存 (Ctrl+Shift+S)"
          disabled={pending}
          onClick={() => task(() => save(true))}
        >
          <SaveAll size={15} />
        </button>
        <button
          title="最近使ったファイル"
          disabled={pending}
          onClick={() => list.current?.showModal()}
        >
          <History size={15} />
        </button>
        <dialog className="recent-files" ref={list}>
          <button onClick={() => list.current?.close()} aria-label="閉じる">
            <X size={16} />
          </button>
          <strong>最近使ったファイル</strong>
          {!recent.length && <p>まだファイルを開いていません</p>}
          {recent.map((f) => (
            <button
              key={f.id}
              onClick={() => {
                list.current?.close();
                task(() => openFile(f));
              }}
            >
              {f.name}
            </button>
          ))}
          {!!recent.length && (
            <button onClick={() => useSession.setState({ recent: [] })}>
              履歴を消去
            </button>
          )}
        </dialog>
        <div className="file-scroll">
          {[{ slot: scratch, name: "自由入力" }, ...tabs].map((t) => (
            <div key={t.slot} className={sample === t.slot ? "selected" : ""}>
              <button
                ref={sample === t.slot ? active : undefined}
                disabled={pending}
                aria-pressed={sample === t.slot}
                onClick={() => activate(t.slot)}
                title={t.name}
              >
                {t.name}
                {"saved" in t && drafts[t.slot] !== t.saved ? " •" : ""}
              </button>
              {"saved" in t && (
                <button
                  disabled={pending}
                  aria-label={t.name + " を閉じる"}
                  onClick={() => closeTab(t)}
                >
                  <X size={12} />
                </button>
              )}
            </div>
          ))}
        </div>
      </div>
    </>
  );
}
