import { useMemo } from "react";
import type { Pair, Run } from "./runner";
import { apply, initial } from "../playback/history";
import { atStep } from "./metrics";

function* updates(run: Run) {
  const state = initial();
  for (const e of run.history.events) {
    apply(state, e);
    if (
      state.calls.length ||
      !(
        e.kind === "ArrayWrite" ||
        e.kind === "ArraySwap" ||
        e.kind === "ArrayRemove" ||
        e.kind === "VariableChanged"
      ) ||
      e.name !== run.inputName
    )
      continue;
    const v = state.vars.findLast((v) => v.name === run.inputName);
    if (v?.scope === 0 && Array.isArray(v.value) && v.changed === e.step)
      yield { event: e, values: v.value, index: atStep(run.points, e.step) };
  }
}
export function difference([a, b]: Pair) {
  const same = JSON.stringify(a.resultValue) === JSON.stringify(b.resultValue);
  const left = updates(a),
    right = updates(b);
  let l, r;
  for (let n = 1; ; n++) {
    const x = left.next(),
      y = right.next();
    if (x.done && y.done) return { same };
    l = x.value || l;
    r = y.value || r;
    const av = l?.values ?? a.initial,
      bv = r?.values ?? b.initial;
    for (let i = 0; i < Math.max(av.length, bv.length); i++) {
      if (av[i] !== bv[i])
        return { same, n, i, positions: [l, r], values: [av[i], bv[i]] };
    }
  }
}
export function Difference({
  runs,
  seek,
}: {
  runs: Pair;
  seek: (i: number) => void;
}) {
  const d = useMemo(() => difference(runs), [runs]);
  return (
    <div className="divergence">
      <strong style={{ color: d.same ? "var(--mint)" : "var(--yellow)" }}>
        最終結果{d.same ? "は一致" : "が不一致"}
      </strong>
      {d.positions ? (
        <>
          　入力配列の更新順で最初の差 ・ {d.n} 回目 [{d.i}
          ]　手法の違いでも差が出ます。
          {d.positions.map((v, i) => {
            const e =
              v?.event ?? runs[i].history.events[runs[i].points[0].step - 1];
            return (
              <button key={i} onClick={() => seek(v?.index ?? 0)}>
                {i ? "B" : "A"}　値 {d.values[i] ?? "なし"} ・ ステップ {e.step}{" "}
                ・ {e.line} 行　
                <code>{runs[i].source.split("\n")[e.line - 1]?.trim()}</code>
              </button>
            );
          })}
        </>
      ) : (
        <>　入力配列の更新順では差なし</>
      )}
      {!d.same && (
        <button
          onClick={() =>
            seek(Math.max(...runs.map((r) => r.points.length)) - 1)
          }
        >
          最後へ　{runs.map((r) => JSON.stringify(r.resultValue)).join(" ／ ")}
        </button>
      )}
    </div>
  );
}
