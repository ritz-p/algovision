import { invoke } from "@tauri-apps/api/core";
import type { Event, Diagnostic } from "./playback/types";
export type Change = {
  step: number;
  scope: number;
  name: string;
  index?: number;
  value: number | boolean | string;
};
export async function execute(
  source: string,
  stdin = "",
  change?: Change,
): Promise<{ Ok: Event[] } | { Err: Diagnostic }> {
  if (new TextEncoder().encode(stdin).length > 32768) {
    return {
      Err: {
        line: 1,
        column: 1,
        message: "標準入力は 32 KiB 以内にしてください",
      },
    };
  }
  const bytes = await invoke<ArrayBuffer>("execute", { source, stdin, change });
  return JSON.parse(new TextDecoder().decode(bytes));
}
export function cancel() {
  void invoke("cancel").catch(() => {});
}
