import type { TestCase } from "./inputLab";

export const maxCaseInput = 4 * 1024 * 1024;
export const maxCaseOutput = 1024 * 1024;

// One transactional record per lesson. Queue writes on the same connection so
// an older edit cannot complete after a newer one.
let database: Promise<IDBDatabase> | undefined;
function open() {
  return (database ??= new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open("algovision-cases", 1);
    req.onupgradeneeded = () => req.result.createObjectStore("lessons");
    req.onerror = () => reject(req.error);
    req.onsuccess = () => resolve(req.result);
  }));
}
export async function savedCases(key: string) {
  const db = await open();
  return new Promise<TestCase[] | undefined>((resolve, reject) => {
    const request = db.transaction("lessons").objectStore("lessons").get(key);
    request.onerror = () => reject(request.error);
    request.onsuccess = () => resolve(request.result);
  });
}
export async function saveCases(key: string, items: TestCase[]) {
  const db = await open();
  await new Promise<void>((resolve, reject) => {
    const tx = db.transaction("lessons", "readwrite");
    tx.oncomplete = () => resolve();
    tx.onabort = () => reject(tx.error ?? Error("保存を中断しました"));
    tx.objectStore("lessons").put(items, key);
  });
}
