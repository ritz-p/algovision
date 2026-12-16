import { useMemo, useState } from "react";
import { useSession } from "../store";
import { charText, type Event, type Variable } from "../playback/types";
import { transition } from "../explore/transition";
import { reads } from "../explore/explain";
type Write = Extract<Event, { kind: "ArrayWrite" }>;
type Node = { index: number; value: number; step: number };
const label = (i: number, c: number) =>
  c ? "[" + Math.floor(i / c) + "][" + (i % c) + "]" : "[" + i + "]";
// A read points to the version of the cell at read time. Never substitute a
// newer write just because the array index matches.
export function pathTo(events: Event[], write: Write, cols: number) {
  const result: {
    target: Node;
    inputs: Node[];
    other: { formula: string; step: number }[];
    reason: string;
  }[] = [];
  let w: Write | undefined = write;
  while (w && result.length < 80 && w.value !== null) {
    const current: Write = w;
    const c = cols ? transition(events, current, cols) : undefined;
    const refs = reads(events, current).filter((r) => r.name === current.name);
    const inputs = refs.map(({ index, value, step }) => ({
      index,
      value,
      step,
    }));
    const other = c && c.decision >= 0 ? [c.pair[1 - c.decision]] : [];
    result.push({
      target: {
        index: current.index,
        value: current.value!,
        step: current.step,
      },
      inputs,
      other,
      reason: c
        ? c.comparison + "　" + c.chosen.formula
        : (current.flow?.expression ?? "初期状態"),
    });
    if (refs.length !== 1) break;
    const prev: Event | undefined =
      events[(refs[0].flow?.inputs[0]?.step ?? 0) - 1];
    w =
      prev?.kind === "ArrayWrite" &&
      prev.name === current.name &&
      prev.index === refs[0].index &&
      prev.step < current.step
        ? prev
        : undefined;
  }
  return result;
}
function caption(e: Event) {
  const name =
    "name" in e
      ? e.name
      : e.kind === "FunctionReturned"
        ? e.function + "()"
        : e.kind === "FunctionEntered"
          ? e.function
          : "行 " + e.line;
  return (
    name +
    ("index" in e ? "[" + e.index + "]" : "") +
    ("value" in e && ["number", "boolean"].includes(typeof e.value)
      ? " = " +
        (e.layout === "chars" && typeof e.value === "number"
          ? charText(e.value)
          : e.value)
      : "")
  );
}
export function links(events: Event[], step: number) {
  const seen = new Set<string>(),
    rows: { e: Event; inputs: Event[] }[] = [];
  for (
    let i = step - 1;
    i >= Math.max(0, step - 512) && rows.length < 10;
    i--
  ) {
    const e = events[i];
    if (!e.flow || !("name" in e) || e.kind === "ArrayRead") continue;
    const key = caption(e).split(" = ")[0];
    if (seen.has(key)) continue;
    seen.add(key);
    const inputs = e.flow.inputs.map((o) => events[o.step - 1]).filter(Boolean);
    if (inputs.length) rows.push({ e, inputs });
  }
  return rows;
}
export function Lineage({ v, auto }: { v?: Variable; auto: boolean }) {
  const { history, step, seek } = useSession(),
    events = history.events;
  const [opened, toggle] = useState<boolean>(),
    [index, pick] = useState(-1);
  const open = opened ?? auto;
  const updates = useMemo(() => {
    if (!open || !v) return [];
    return (v.cells ?? [])
      .map((o) => events[o.step - 1])
      .filter(
        (e): e is Write =>
          e?.kind === "ArrayWrite" && e.name === v.name && e.value !== null,
      )
      .sort((a, b) => a.step - b.step);
  }, [events, v?.cells, v?.name, open]);
  if (!events.length) return null;
  const relevant = updates.findLast(
    (e) => e.step <= step && (index < 0 || e.index === index),
  );
  const cols = v?.cols ?? 0;
  const path = relevant ? pathTo(events, relevant, cols) : [];
  const deps = open ? links(events, step) : [];
  const node = (t: Node, key: string) => (
    <button key={key} title={"ステップ " + t.step} onClick={() => seek(t.step)}>
      {label(t.index, cols)} ={" "}
      {events[t.step - 1]?.layout === "chars" ? charText(t.value) : t.value}
    </button>
  );
  return (
    <div className="lineage">
      <button aria-expanded={open} onClick={() => toggle(!open)}>
        {open ? "▾" : "▸"} 依存図・状態遷移
      </button>
      {open && (
        <div className="lineage-body">
          {updates.length > 0 && (
            <div>
              <b>{v?.name} の復元</b>　
              <select
                aria-label="復元する状態"
                value={index}
                onChange={(e) => pick(+e.target.value)}
              >
                <option value={-1}>直近の更新</option>
                {Array.from(new Set(updates.map((u) => u.index)))
                  .sort((a, b) => a - b)
                  .map((i) => (
                    <option key={i} value={i}>
                      {label(i, cols)}
                    </option>
                  ))}
              </select>
              {path.length === 0 && (
                <small>　この状態はまだ更新されていません</small>
              )}
              {path.map(({ inputs, other, target, reason }) => (
                <div className="lineage-row" key={target.step}>
                  <div>
                    {inputs.map((v, i) => node(v, "a" + i))}
                    {other.map((v, i) => (
                      <s key={i}>
                        不採用{" "}
                        <button onClick={() => seek(v.step)}>
                          {v.formula}
                        </button>
                      </s>
                    ))}
                  </div>{" "}
                  → {node(target, "t")}
                  <small>{reason}</small>
                </div>
              ))}
            </div>
          )}
          <b>直近の入力 → 更新先</b>
          {deps.map(({ e, inputs }) => (
            <div className="lineage-row" key={e.step}>
              <div>
                {inputs.slice(0, 6).map((src, i) => (
                  <button key={i} onClick={() => seek(src.step)}>
                    {caption(src)}
                  </button>
                ))}
                {inputs.length > 6 ? "…" : ""}
              </div>{" "}
              → <button onClick={() => seek(e.step)}>{caption(e)}</button>
            </div>
          ))}
          {!deps.length && <small>　入力元を持つ更新を待っています</small>}
        </div>
      )}
    </div>
  );
}
