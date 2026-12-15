import { useState } from "react";
import { useSession } from "../store";
import { modes, type Mode, type Binding } from "../visualization/model";
import { infer } from "../visualization/infer";
import { stops } from "../playback/focus";
const roles: Record<string, string> = {
  current: "現在位置",
  target: "探す値",
  goal: "ゴール",
  head: "先頭",
  root: "根",
  row: "行",
  left: "左の子",
  right: "右の子",
  path: "経路",
  seen: "訪問済み",
  distance: "距離",
  previous: "直前の頂点",
  frontier: "探索待ち",
  next: "次の要素",
  red: "赤ノード",
  operations: "操作列",
};
const arrays = [
  "left",
  "right",
  "path",
  "seen",
  "distance",
  "previous",
  "frontier",
  "next",
  "red",
  "operations",
];
const byMode: Partial<Record<Mode, string[]>> = {
  graph: [
    "current",
    "goal",
    "distance",
    "seen",
    "previous",
    "frontier",
    "head",
    "path",
  ],
  linked: ["root", "left", "right", "red", "operations"],
  chain: ["head", "next", "current"],
  queue: ["head", "current"],
  maze: ["current", "goal", "path", "seen", "distance"],
  grid: ["row", "current", "path"],
  forest: ["current", "target"],
};
export function Roles({ done }: { done: () => void }) {
  const { history, source, views } = useSession();
  const main = views.frames.get("main")!,
    spec = main.primary;
  const arraysInMain = new Map<string, number>(),
    numbers = new Set<string>();
  let depth = 0;
  for (const e of history.events) {
    if (e.kind === "FunctionEntered") depth++;
    else if (e.kind === "FunctionReturned") depth--;
    else if (!depth) {
      if (e.kind === "ArrayCreated" && !arraysInMain.has(e.name))
        arraysInMain.set(e.name, e.step);
      if (e.kind === "VariableDeclared" && typeof e.value === "number")
        numbers.add(e.name);
    }
  }
  const targets = [...arraysInMain.keys()],
    scalars = [...numbers];
  const [name, pick] = useState(spec?.name ?? targets[0]),
    [mode, change] = useState<Mode>(spec?.mode ?? "bars"),
    [fields, assign] = useState(spec?.fields ?? {});
  const active = byMode[mode] ?? ["current", "target"];
  function apply(view?: Binding) {
    const next = infer(source, history.events);
    if (view) {
      next.primary = view;
      next.frames.get("main")!.primary = view;
      next.byName.set(view.name, view);
    }
    const at = view && arraysInMain.get(view.name);
    useSession.setState({
      views: next,
      route: undefined,
      points: stops(
        history.events,
        next.primary,
        !view &&
          !next.primary?.fields.atlas &&
          history.tree.automatic &&
          next.primary?.origin !== "comment",
      ),
      step: Math.max(useSession.getState().step, at ?? 0),
    });
    done();
  }
  if (!targets.length)
    return <p>main で配列を作成し、実行してから設定してください。</p>;
  return (
    <>
      <h3>主図に使う変数</h3>
      <p>今回の実行の main に適用します。再実行すると自動判定に戻ります。</p>
      <div className="roles">
        <label>
          主対象
          <select
            value={name}
            onChange={(e) => {
              pick(e.target.value);
              assign({});
            }}
          >
            {targets.map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
        <label>
          表示方法
          <select value={mode} onChange={(e) => change(e.target.value as Mode)}>
            {Object.entries(modes).map(([k, title]) => (
              <option key={k} value={k}>
                {title}
              </option>
            ))}
          </select>
        </label>
        {active.map((role) => (
          <label key={role}>
            {roles[role]}
            <select
              aria-label={roles[role]}
              value={fields[role] ?? ""}
              onChange={(e) => assign({ ...fields, [role]: e.target.value })}
            >
              <option value="">指定なし</option>
              {(arrays.includes(role) ? targets : scalars).map((n) => (
                <option key={n}>{n}</option>
              ))}
            </select>
          </label>
        ))}
      </div>
      <div className="studio-row">
        <button onClick={() => apply()}>自動判定に戻す</button>
        <button
          className="run"
          onClick={() =>
            apply({
              name,
              mode,
              origin: "gui",
              reason: "実験ツールで変数の役割を設定",
              fields: Object.fromEntries(
                active
                  .filter(
                    (k) =>
                      fields[k] &&
                      (arrays.includes(k) ? targets : scalars).includes(
                        fields[k],
                      ),
                  )
                  .map((k) => [k, fields[k]]),
              ),
            })
          }
        >
          図に適用
        </button>
      </div>
    </>
  );
}
