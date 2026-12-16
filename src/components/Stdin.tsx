import { useState } from "react";
import { ChevronDown, ChevronRight, Terminal } from "lucide-react";
import { useSession } from "../store";
import { samples, scratch } from "../samples";
import { inputExamples } from "../editor/inputExamples";
import "./stdin.css";

export function Stdin() {
  const { source, sample, inputs, drafts, edit, load } = useSession();
  const stdin = inputs[sample];
  const [expanded, setExpanded] = useState<boolean>();
  const open =
    expanded ?? (stdin.length > 0 || /\b(?:input\s*!|stdin\s*\()/.test(source));
  const bytes = new TextEncoder().encode(stdin).length;
  const tooLarge = bytes > 32768;
  function example(index: number) {
    const item = inputExamples[index];
    if (!item) return;
    const changed =
      drafts[scratch] !== samples[scratch].source || inputs[scratch] !== "";
    if (
      changed &&
      (drafts[scratch] !== item.source || inputs[scratch] !== item.stdin) &&
      !window.confirm("自由入力のコードと標準入力をサンプルに置き換えますか？")
    )
      return;
    setExpanded(true);
    load(scratch, item);
  }
  return (
    <div className="stdin">
      <div className="stdin-bar">
        <button
          type="button"
          aria-expanded={open}
          aria-label="標準入力"
          onClick={() => setExpanded(!open)}
        >
          {open ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
          <Terminal size={14} />
          標準入力
        </button>
        <span
          className={tooLarge ? "overflow" : ""}
          role={tooLarge ? "alert" : undefined}
        >
          {tooLarge ? "32 KiB 超過" : bytes + " B"}
        </span>
        <select
          aria-label="標準入力の例"
          title="自由入力にコードと入力例を読み込む"
          value=""
          onChange={(e) => example(Number(e.target.value))}
        >
          <option value="" disabled>
            入力例を開く
          </option>
          {inputExamples.map(({ title }, i) => (
            <option key={title} value={i}>
              {title}
            </option>
          ))}
        </select>
        {open && (
          <button disabled={!stdin} onClick={() => edit(source, "")}>
            消去
          </button>
        )}
      </div>
      {open && (
        <>
          <textarea
            spellCheck={false}
            aria-label="標準入力データ"
            aria-invalid={tooLarge}
            placeholder="入力を貼り付けて F5 で実行"
            value={stdin}
            onChange={(e) => edit(source, e.target.value)}
          />
          <div className="stdin-note">
            最大 32 KiB ・ 履歴 JSON に入力も保存されます
          </div>
        </>
      )}
    </div>
  );
}
