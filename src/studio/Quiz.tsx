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
        level:
          options.length === 3
            ? "初級"
            : options.length === 2
              ? "中級"
              : "上級",
        hint:
          e.kind === "Comparison"
            ? "左右の大小を先に比べ、等しい場合に成立する演算子か確認しましょう。"
            : e.flow?.operands && e.flow.operator
              ? "計算に使う値　" +
                e.flow.operands.join(" " + e.flow.operator + " ")
              : options.length
                ? "添字で値を参照する箇所と、swap や remove を呼ぶ箇所を区別しましょう。"
                : "代入の右辺を先に計算します。複合代入では更新前の値も使います。",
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
export function drills(events: Event[], kind: string) {
  const records = events.filter(
    (
      e,
    ): e is Extract<
      Event,
      { kind: "ArrayWrite" | "VariableChanged" | "ArrayRead" }
    > & { value: number } =>
      (e.kind === "VariableChanged" ||
        e.kind === "ArrayWrite" ||
        e.kind === "ArrayRead") &&
      typeof e.value === "number",
  );
  return records.flatMap((e, index) => {
    const label = (f: typeof e) =>
      f.name +
      ("index" in f ? "[" + f.index + "]" : "") +
      (f.kind === "ArrayRead" ? " → " : " ← ");
    const target = label(e);
    const actual = e.value,
      calc = e.flow?.expression;
    const options: string[] = [];
    if (kind === "間違い探し") {
      // Use disjoint groups so review can identify a question by its step.
      if (index % 3 !== 2) return [];
      const facts = records.slice(index - 2, index + 1);
      const wrong = (e.step + e.line) % 3;
      facts.forEach((f, i) => {
        const value = f.value;
        options[i] =
          "#" +
          f.step +
          "　" +
          label(f) +
          (i === wrong
            ? value + (value === Number.MAX_SAFE_INTEGER ? -1 : 1)
            : value);
      });
      const bad = facts[wrong];
      return [
        {
          step: bad.step,
          line: bad.line,
          question: "実行履歴と違う記録を 1 つ選んでください",
          options,
          answer: options[wrong],
          level: kind,
          hint: "各ステップの更新前の値と式を比べましょう。",
          actual: "#" + bad.step + "　" + detail(bad),
        },
      ];
    }
    return [
      {
        step: e.step,
        line: e.line,
        question: target + (calc ? calc + " → " : "") + " □",
        options,
        answer: String(actual),
        level: kind,
        hint: "式を計算して空欄に整数を入れます。",
        actual: detail(e),
      },
    ];
  });
}
export function Quiz({ done }: { done: () => void }) {
  const { step, history, source, seek } = useSession();
  const [level, filter] = useState("すべて"),
    [missed, review] = useState<number[]>([]),
    [hint, reveal] = useState(false);
  const [reviewType, retain] = useState("すべて");
  const kind = level === "復習" ? reviewType : level;
  const all = useMemo(
    () =>
      kind === "穴埋め" || kind === "間違い探し"
        ? drills(history.events, kind)
        : questions(history.events),
    [history, kind],
  );
  const list = useMemo(
    () =>
      level === "復習"
        ? all.filter((q) => missed.includes(q.step))
        : all.filter((q) => level === "すべて" || q.level === level),
    [all, level, missed],
  );
  const [index, pick] = useState(() =>
      Math.max(
        0,
        list.findIndex((q) => q.step > step),
      ),
    ),
    [choice, answer] = useState(""),
    [checked, check] = useState(false),
    [score, count] = useState([0, 0]);
  function reset(next: number) {
    pick(next);
    answer("");
    check(false);
    reveal(false);
  }
  const menu = (
    <div className="studio-row">
      <select
        aria-label="難易度"
        value={level}
        onChange={(e) => {
          if (e.target.value !== "復習") {
            if (
              (["穴埋め", "間違い探し"].includes(e.target.value) ||
                ["穴埋め", "間違い探し"].includes(reviewType)) &&
              e.target.value !== reviewType
            )
              review([]);
            retain(e.target.value);
          }
          filter(e.target.value);
          reset(0);
        }}
      >
        {["すべて", "初級", "中級", "上級", "穴埋め", "間違い探し", "復習"].map(
          (l) => (
            <option key={l} value={l}>
              {l}
              {l === "復習" ? " (" + missed.length + ")" : ""}
            </option>
          ),
        )}
      </select>
      <span>
        正答率 {score[1] ? Math.round((100 * score[0]) / score[1]) + "%" : "—"}{" "}
        ・ 正解 {score[0]} / {score[1]}
      </span>
    </div>
  );
  const q = list[index];
  if (!q)
    return (
      <>
        {menu}
        <p>
          {level === "復習"
            ? "復習する問題はありません。"
            : "この難易度の問題はありません。実行後に比較・配列操作・整数の更新から出題します。"}
        </p>
      </>
    );
  const start =
    kind === "間違い探し" ? Number(q.options[0].match(/\d+/)?.[0]) : q.step;
  const before = history.at(start - 1);
  const correct = choice.trim() === q.answer;
  return (
    <>
      {menu}
      <h3>操作を予測　{q.level}</h3>
      <p>
        {kind === "間違い探し"
          ? "記録をコードと照らし合わせましょう"
          : "ステップ " + q.step + " の直前 ・ " + q.line + " 行目"}
      </p>
      <pre>
        {kind === "間違い探し"
          ? q.options
              .map((o) => {
                const n = Number(o.match(/\d+/)?.[0]);
                return (
                  "#" +
                  n +
                  "　" +
                  source.split("\n")[history.events[n - 1].line - 1].trim()
                );
              })
              .join("\n")
          : source.split("\n")[q.line - 1]}
      </pre>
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
      {!checked &&
        (hint ? (
          <p>{q.hint}</p>
        ) : (
          <button onClick={() => reveal(true)}>ヒント</button>
        ))}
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
              if (!correct && !missed.includes(q.step))
                review([...missed, q.step]);
              if (correct && level !== "復習")
                review(missed.filter((n) => n !== q.step));
              count([score[0] + Number(correct), score[1] + 1]);
              seek(q.step);
            }}
          >
            答え合わせ
          </button>
        ) : (
          <button
            onClick={() => {
              if (level === "復習" && correct) {
                review(missed.filter((n) => n !== q.step));
                reset(index >= list.length - 1 ? 0 : index);
              } else reset((index + 1) % list.length);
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
