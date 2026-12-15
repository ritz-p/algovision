import { useMemo, useState } from "react";
import { useSession } from "../store";
import { detail } from "../playback/describe";
import type { Event } from "../playback/types";
export function questions(events: Event[]) {
  return events.flatMap((e) => {
    const item = (question: string, answer: string, options: string[] = []) => [
      {
        step: e.step,
        line: e.line,
        question,
        answer,
        options,
        actual: detail(e),
      },
    ];
    if (
      e.kind === "Comparison" &&
      typeof e.lhs === "number" &&
      typeof e.rhs === "number"
    )
      return item(
        e.lhs + " " + e.op + " " + e.rhs + " の判定は？",
        String(e.result),
        ["true", "false"],
      );
    if (e.kind === "ArrayWrite" && e.value !== null)
      return item(
        e.name + " の位置 " + e.index + " に書き込む整数は？",
        String(e.value),
      );
    if (e.kind === "VariableChanged" && typeof e.value === "number")
      return item(e.name + " の更新後の整数は？", String(e.value));
    if (
      e.kind === "ArraySwap" ||
      e.kind === "ArrayRead" ||
      e.kind === "ArrayRemove"
    )
      return item(
        e.name + " に対する次の操作は？",
        e.kind === "ArraySwap"
          ? "交換"
          : e.kind === "ArrayRead"
            ? "読み取り"
            : "削除",
        ["交換", "読み取り", "削除"],
      );
    return [];
  });
}
export function Quiz({ done }: { done: () => void }) {
  const { step, history, source, seek } = useSession();
  const list = useMemo(() => questions(history.events), [history]);
  const [index, pick] = useState(() =>
      Math.max(
        0,
        list.findIndex((q) => q.step > step),
      ),
    ),
    [choice, answer] = useState(""),
    [checked, check] = useState(false),
    [score, count] = useState([0, 0]);
  const q = list[index];
  if (!q) return <p>実行後に比較・配列操作・整数の更新から出題します。</p>;
  const before = history.at(q.step - 1);
  const correct = choice.trim() === q.answer;
  return (
    <>
      <h3>
        操作を予測　正解 {score[0]} / {score[1]}
      </h3>
      <p>
        ステップ {q.step} の直前 ・ {q.line} 行目
      </p>
      <pre>{source.split("\n")[q.line - 1]}</pre>
      <pre>
        {before.vars
          .map(
            (v) =>
              v.name +
              " = " +
              (Array.isArray(v.value)
                ? "[" + v.value.join(", ") + "]"
                : String(v.value)),
          )
          .join("\n")}
      </pre>
      <h3>{q.question}</h3>
      <div className="studio-row">
        {q.options.length ? (
          q.options.map((x) => (
            <button
              key={x}
              disabled={checked}
              aria-pressed={choice === x}
              onClick={() => answer(x)}
            >
              {x}
            </button>
          ))
        ) : (
          <input
            aria-label="予測した整数"
            value={choice}
            disabled={checked}
            onChange={(e) => answer(e.target.value)}
          />
        )}
        {!checked ? (
          <button
            className="run"
            disabled={!choice.trim()}
            onClick={() => {
              check(true);
              count([score[0] + Number(correct), score[1] + 1]);
              seek(q.step);
            }}
          >
            答え合わせ
          </button>
        ) : (
          <button
            onClick={() => {
              pick((index + 1) % list.length);
              answer("");
              check(false);
            }}
          >
            次の問題
          </button>
        )}
      </div>
      {checked && (
        <>
          <p role="status">
            {correct ? "正解" : "正解は " + q.answer}　{q.actual}
          </p>
          <button onClick={done}>このステップを図で確認</button>
        </>
      )}
    </>
  );
}
