import { invoke } from "@tauri-apps/api/core";
import type { Event, Diagnostic } from "./playback/types";
export async function execute(
  source: string,
): Promise<{ Ok: Event[] } | { Err: Diagnostic }> {
  const bytes = await invoke<ArrayBuffer>("execute", { source });
  return JSON.parse(new TextDecoder().decode(bytes));
}
export function cancel() {
  void invoke("cancel").catch(() => {});
}
