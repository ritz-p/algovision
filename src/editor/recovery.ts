import { useSession } from "../store";
import { restoreWorkspace, snapshot } from "./workspace";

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
    const data = await new Promise<ReturnType<typeof snapshot> | undefined>(
      (resolve, reject) => {
        const req = db
          .transaction("sessions")
          .objectStore("sessions")
          .get("current");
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
    useSession.subscribe((s, prev) => {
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
        const tx = db.transaction("sessions", "readwrite");
        tx.objectStore("sessions").put(snapshot(s), "current");
        tx.onabort = failed;
        tx.oncomplete = () => {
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
