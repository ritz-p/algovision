import { useMemo } from "react";
import { changedPrefix, watch } from "./watch";
import { useSession } from "../store";
import type { Variable } from "../playback/types";
export function WatchLine({ vars }: { vars: Variable[] }) {
  const { rules, sample, hits, step, seek, disabledRules } = useSession();
  const rule = rules[sample],
    expr = useMemo(
      () =>
        rule.startsWith(changedPrefix)
          ? watch(rule.slice(changedPrefix.length))
          : null,
      [rule],
    );
  if (!expr) return null;
  let value;
  try {
    value = String(expr(vars));
  } catch (e) {
    value = (e as Error).message;
  }
  const next = hits.find((n) => n > step);
  return (
    <div className="watch-line">
      <code>
        ◉ {rule.slice(changedPrefix.length)} = {value}
      </code>
      <span className="spacer" />
      {disabledRules[sample] ? "停止無効" : hits.length + " 回変化"}
      <button disabled={!next} onClick={() => next && seek(next)}>
        次の変化
      </button>
    </div>
  );
}
