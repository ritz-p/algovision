import { useSession } from "../store";
import { highlights, type ArrayVar, type Binding } from "./model";
import { cellText, type Event, type Variable } from "../playback/types";
const roles: Record<string, string> = {
  frontier: "待機列",
  distance: "距離",
  seen: "訪問",
  estimate: "推定",
  previous: "直前",
  order: "順序",
  spanning: "親",
  degree: "入次数",
  parent: "親",
  pattern: "パターン",
  prefix: "接頭辞",
  red: "色",
  terminal: "語末",
  next: "次",
  path: "復元",
  chosen: "採用",
};
export function Companions({
  arrays,
  main,
  binding,
  vars,
  event,
  all,
  select,
}: {
  arrays: ArrayVar[];
  main: ArrayVar;
  binding?: Binding;
  vars: Variable[];
  event?: Event;
  all: boolean;
  select: (name: string) => void;
}) {
  const fields = binding?.fields ?? {};
  const num = (key: string) =>
    Number(vars.findLast((v) => v.name === fields[key])?.value);
  const aux = arrays.filter((a) => a !== main);
  const related = Object.keys(roles).flatMap((role) =>
    aux.filter((a) => a.name === fields[role]),
  );
  if (binding?.fields.path && binding.mode === "grid")
    related.unshift(
      ...aux.filter(
        (a) =>
          a.name !== fields.path &&
          a.value.length > 0 &&
          a.changed === event?.step,
      ),
    );
  const list = [
    ...new Set([...related, ...aux.filter((a) => !a.cols), ...aux]),
  ];
  if (!list.length) return null;
  return (
    <div className={"companions" + (all ? " all" : "")} aria-label="補助配列">
      {(all ? list : list.slice(0, 2)).map((a) => {
        const role = Object.keys(roles).find((k) => fields[k] === a.name);
        const hot = highlights(event, a.name);
        const start = role === "frontier" ? Math.max(0, num("head") || 0) : 0;
        const cursor =
          role === "pattern"
            ? num("matched")
            : role === "frontier"
              ? NaN
              : num("current");
        return (
          <div className="aux-row" key={a.name}>
            <button
              title={a.name + " を主表示にする"}
              onClick={() => select(a.name)}
            >
              {role ? roles[role] + " · " : ""}
              {a.name}
            </button>
            <div>
              {a.value.length <= start && <small>空</small>}
              {a.value.slice(start).map((v, j) => {
                const i = start + j;
                return (
                  <span
                    className={
                      hot.includes(i) ? "hot" : i === cursor ? "cursor" : ""
                    }
                    key={i}
                    data-watch={i}
                    onClick={() =>
                      useSession.getState().inspectHistory({
                        scope: a.scope,
                        name: a.name,
                        index: i,
                      })
                    }
                    title={
                      a.name +
                      "[" +
                      i +
                      "] = " +
                      cellText(a.type, v) +
                      "　更新履歴"
                    }
                  >
                    {role === "red"
                      ? v
                        ? "赤"
                        : "黒"
                      : role === "distance" && v === -1 && !fields.reached
                        ? "∞"
                        : cellText(a.type, v)}
                  </span>
                );
              })}
            </div>
          </div>
        );
      })}
    </div>
  );
}
