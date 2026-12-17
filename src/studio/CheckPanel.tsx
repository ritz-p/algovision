import { useMemo, useState } from "react";
import { useSession } from "../store";
import { samples } from "../samples";
import { checks, rules, type Rule } from "./checks";

export function CheckPanel({ done }: { done: () => void }) {
  const { sample, history, source, seek } = useSession();
  const file = (samples[sample]?.file ?? "").replace(/\.rs$/, "") as Rule;
  const [mode, set] = useState<Rule>(rules[file] ? file : "bubble_sort");
  const arrays = useMemo(
    () =>
      history.events.flatMap((e) =>
        e.kind === "ArrayCreated" && e.scope === 0 && Array.isArray(e.value)
          ? [e.name]
          : [],
      ),
    [history],
  );
  const [name, choose] = useState(arrays[0] ?? "");
  const rows = useMemo(
    () => checks(history, mode, name),
    [history, mode, name],
  );
  const bad = rows.find((r) => !r.ok);
  const event = bad && history.events[bad.step - 1];
  return (
    <>
      <h3>不変条件を検証</h3>
      <div className="studio-row">
        <select
          aria-label="検査する条件"
          value={mode}
          onChange={(e) => set(e.target.value as Rule)}
        >
          {Object.entries(rules).map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
        {mode !== "avl" && (
          <select
            aria-label="検査する配列"
            value={name}
            onChange={(e) => choose(e.target.value)}
          >
            {arrays.map((a, i) => (
              <option key={i}>{a}</option>
            ))}
          </select>
        )}
      </div>
      <p>
        {mode === "avl"
          ? "外側のループの各操作後に root から到達する keys・left・right を検査します。空の子は nil です。"
          : mode === "binary"
            ? "昇順の固定配列で key が未発見の間、候補 [lo, hi) 内に残るかを確認します。hit の初期値は配列長です。"
            : "main 直下の最初のループの各周回後と終了時に、昇順と要素の保持を調べます。"}
      </p>
      <p role="status">
        {bad
          ? "最初の違反 ・ " + bad.reason
          : rows.length
            ? rows.length + " 回の検査で違反なし"
            : "対応する例を実行するか、変数とループの構成を確認してください。"}
      </p>
      {bad && event && (
        <>
          <pre>
            {event.line} 行　{source.split("\n")[event.line - 1]}
          </pre>
          <button
            className="run"
            onClick={() => {
              seek(bad.step);
              done();
            }}
          >
            ステップ {bad.step} で確認
          </button>
        </>
      )}
    </>
  );
}
