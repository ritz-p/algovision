import { useSession } from "../store";
import { restoreWorkspace, snapshot } from "./workspace";

import { checkpoints, type Revision } from "./versions";
let connection: IDBDatabase | undefined;
export function readHistory(): Promise<Revision[]> {
  return new Promise((resolve, reject) => {
    if (!connection) return reject(Error("下書きの保存領域を開けません"));
    const req = connection
      .transaction("sessions")
      .objectStore("sessions")
      .get("versions");
    req.onsuccess = () => resolve(req.result ?? []);
    req.onerror = () => reject(req.error);
  });
}
export function clearHistory() {
  return new Promise<void>((resolve, reject) => {
    if (!connection) return reject(Error("下書きの保存領域を開けません"));
    const tx = connection.transaction("sessions", "readwrite");
    tx.objectStore("sessions").delete("versions");
    tx.oncomplete = () => resolve();
    tx.onabort = () => reject(tx.error);
  });
}
function openStore() {
  return new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open("algovision-workspace", 1);
    req.onupgradeneeded = () => req.result.createObjectStore("sessions");
    req.onblocked = () => reject(Error("ほかのウィンドウで使用中です"));
    req.onerror = () => reject(req.error);
    req.onsuccess = () => resolve(req.result);
  });
}
export async function recover() {
  try {
    const db = await openStore();
    connection = db;
    let revision: string | undefined;
    const data = await new Promise<ReturnType<typeof snapshot> | undefined>(
      (resolve, reject) => {
        const store = db.transaction("sessions").objectStore("sessions");
        const marker = store.get("revision");
        marker.onsuccess = () => {
          revision = marker.result;
        };
        marker.onerror = () => reject(marker.error);
        const req = store.get("current");
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => reject(req.error);
      },
    );
    const w = restoreWorkspace(data);
    useSession.setState({ ...w, source: w.drafts[w.sample] });
    const failed = () =>
      useSession.setState({
        storageError:
          "自動保存に失敗しました。ソースをファイルに保存してください",
      });
    // Start the transaction on the edit itself, including the last keystroke
    // before a close. IndexedDB serializes readwrite transactions in order.
    const checkpointAt = new Map<string, number>();
    let conflict = false;
    useSession.subscribe((s, prev) => {
      if (conflict) return;
      if (
        s.sample === prev.sample &&
        s.tabs === prev.tabs &&
        s.drafts === prev.drafts &&
        s.inputs === prev.inputs &&
        s.breaks === prev.breaks &&
        s.rules === prev.rules &&
        s.disabledRules === prev.disabledRules &&
        s.mode === prev.mode &&
        s.recent === prev.recent
      )
        return;
      try {
        const now = Date.now();
        const entries = checkpoints(prev, s, now).filter(
          (v) =>
            v.closed ||
            s.sample !== prev.sample ||
            now - (checkpointAt.get(v.key) ?? 0) >= 60_000,
        );
        for (const v of entries) checkpointAt.set(v.key, now);
        const data = snapshot(s);
        const next = crypto.randomUUID();
        const tx = db.transaction("sessions", "readwrite");
        const store = tx.objectStore("sessions");
        // Compare and write in a single transaction, including across windows.
        const marker = store.get("revision");
        marker.onsuccess = () => {
          if (conflict || marker.result !== revision) {
            conflict = true;
            tx.abort();
            return;
          }
          store.put(data, "current");
          store.put(next, "revision");
          if (entries.length) {
            const history = store.get("versions");
            history.onsuccess = () => {
              store.put(
                [...entries, ...(history.result ?? [])].slice(0, 12),
                "versions",
              );
            };
          }
        };
        tx.onabort = () => {
          for (const v of entries)
            if (checkpointAt.get(v.key) === now) checkpointAt.delete(v.key);
          if (conflict)
            useSession.setState({
              storageError:
                "別ウィンドウで変更されました。自動保存を停止しました。別名保存してから開き直してください。",
            });
          else failed();
        };
        tx.oncomplete = () => {
          revision = next;

          if (useSession.getState().storageError)
            useSession.setState({ storageError: undefined });
        };
      } catch {
        failed();
      }
    });
  } catch {
    useSession.setState({
      storageError: "作業データを開けません。自動保存は停止中です",
    });
  }
}
