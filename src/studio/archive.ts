import type { Event } from "../playback/types";
import { execute } from "../engine";
export const limit = 32 * 1024 * 1024;
export function archive(
  source: string,
  events: Event[],
  step: number,
  focus: boolean,
) {
  const json = JSON.stringify({
    format: "algovision",
    version: 1,
    source,
    step,
    focus,
    events,
  });
  if (new TextEncoder().encode(json).length > limit)
    throw Error("履歴が 32 MiB を超えています");
  return json;
}
// Only consume events attested by the local bounded interpreter. No event or
// source in a file goes to a compiler, shell, JavaScript evaluator or network.
export async function verified(json: string, verify = execute) {
  if (json.length > limit || new TextEncoder().encode(json).length > limit)
    throw Error("最大 32 MiB です");
  const data = JSON.parse(json);
  if (
    data?.format !== "algovision" ||
    data.version !== 1 ||
    typeof data.source !== "string" ||
    new TextEncoder().encode(data.source).length > 32768 ||
    typeof data.focus !== "boolean" ||
    !Number.isInteger(data.step) ||
    data.step < 0 ||
    !Array.isArray(data.events) ||
    !data.events.length ||
    data.events.length > 60000 ||
    data.step > data.events.length ||
    data.events.at(-1)?.kind !== "ExecutionFinished" ||
    data.events.some((e: Event, i: number) => e?.step !== i + 1)
  )
    throw Error("履歴形式・バージョン・再生位置を確認してください");
  const result = await verify(data.source);
  if (
    "Err" in result ||
    JSON.stringify(data.events) !== JSON.stringify(result.Ok)
  )
    throw Error("現在の実行器による検証結果と履歴が一致しません");
  return {
    source: data.source as string,
    step: data.step as number,
    focus: data.focus as boolean,
    events: result.Ok,
  };
}
