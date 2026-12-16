import type { Event } from "../playback/types";
import { execute } from "../engine";
export const limit = 32 * 1024 * 1024;
// Version 2 stores static locations once. Step is the row number, scope and
// operand origins use relative indices. Never expand a file supplied dictionary.
function pack(events: Event[]) {
  const locations: unknown[] = [];
  const keys = new Map<string, number>();
  let prev = 0;
  const rows = events.map(
    ({ kind, line, column, scope, step, flow, ...rest }) => {
      const { expression, operator, inputs, ...detail } = flow ?? {};
      const location = { kind, line, column, expression, operator };
      const key = JSON.stringify(location);
      let id = keys.get(key);
      if (id === undefined) {
        id = locations.length;
        keys.set(key, id);
        locations.push(location);
      }
      const delta = scope - prev;
      prev = scope;
      const row: unknown[] = [id, delta];
      if (Object.keys(rest).length || flow) row.push(rest);
      if (flow)
        row.push(
          inputs?.map(({ step: origin, ...o }) => [step - origin, o]),
          detail,
        );
      return row;
    },
  );
  return { locations, rows };
}
export function archive(
  source: string,
  events: Event[],
  step: number,
  focus: boolean,
  stdin = "",
) {
  const compact = events.length >= 512;
  const json = JSON.stringify({
    format: "algovision",
    version: compact ? 2 : 1,
    source,
    ...(stdin ? { stdin } : {}),
    step,
    focus,
    events: compact ? pack(events) : events,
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
    ![1, 2].includes(data.version) ||
    typeof data.source !== "string" ||
    new TextEncoder().encode(data.source).length > 32768 ||
    (data.stdin !== undefined &&
      (typeof data.stdin !== "string" ||
        new TextEncoder().encode(data.stdin).length > 32768)) ||
    typeof data.focus !== "boolean" ||
    !Number.isInteger(data.step) ||
    data.step < 0 ||
    (data.version === 2
      ? !Array.isArray(data.events?.rows) ||
        !data.events.rows.length ||
        data.events.rows.length > 60000 ||
        data.step > data.events.rows.length ||
        !Array.isArray(data.events.locations)
      : !Array.isArray(data.events) ||
        !data.events.length ||
        data.events.length > 60000 ||
        data.step > data.events.length ||
        data.events.at(-1)?.kind !== "ExecutionFinished" ||
        data.events.some((e: Event, i: number) => e?.step !== i + 1))
  )
    throw Error("履歴形式・バージョン・再生位置を確認してください");
  const result = await verify(data.source, data.stdin ?? "");
  if (
    "Err" in result ||
    (JSON.stringify(data.events) !==
      JSON.stringify(data.version === 2 ? pack(result.Ok) : result.Ok) &&
      !(
        data.stdin &&
        JSON.stringify(data.events) ===
          JSON.stringify(
            data.version === 2 ? pack(result.Ok) : result.Ok,
            (key, v) => (key === "input_span" ? undefined : v),
          )
      ) &&
      !(
        data.version === 1 &&
        JSON.stringify(data.events) ===
          JSON.stringify(result.Ok, (key, v) =>
            key === "operands" ? undefined : v,
          )
      ))
  )
    throw Error("現在の実行器による検証結果と履歴が一致しません");
  return {
    source: data.source as string,
    ...(data.stdin ? { stdin: data.stdin as string } : {}),
    step: data.step as number,
    focus: data.focus as boolean,
    events: result.Ok,
  };
}
