import { Cases } from "./Cases";
import { inputGraph } from "../editor/inputGraph";
import { GraphPreview } from "./InputGraph";
import {
  byteLength,
  maxBytes,
  currentRead,
  inputIndex,
} from "../editor/inputLab";
import { useState, useRef, useMemo, useLayoutEffect } from "react";
import { ChevronDown, ChevronRight, Terminal } from "lucide-react";
import { useSession } from "../store";
import { samples, scratch } from "../samples";
import { inputExamples, labExamples } from "../editor/inputExamples";
import "./stdin.css";

const examples = [...inputExamples, ...labExamples];
export function Stdin() {
  const { source, sample, inputs, drafts, edit, load, history, step, busy } =
    useSession();
  const stdin = inputs[sample];
  const [expanded, setExpanded] = useState<boolean>();
  const open =
    expanded ?? (stdin.length > 0 || /\b(?:input\s*!|stdin\s*\()/.test(source));
  const bytes = useMemo(() => byteLength(stdin), [stdin]);
  const tooLarge = bytes > maxBytes;
  const [panel, display] = useState<"cases" | "graph">();
  const [focus, editing] = useState(false);
  const graph = useMemo(
    () => (!tooLarge ? inputGraph(stdin) : undefined),
    [stdin, tooLarge],
  );
  const reads = useMemo(
    () => inputIndex(tooLarge ? "" : stdin, history.events),
    [stdin, history, tooLarge],
  );
  const range = currentRead(reads, step);
  const at = range?.ordinal ?? 0;
  const line = useMemo(
    () => (range ? stdin.slice(0, range.start).split("\n").length : undefined),
    [range, stdin],
  );
  const editor = useRef<HTMLTextAreaElement>(null),
    overlay = useRef<HTMLPreElement>(null);
  function align() {
    const a = editor.current,
      b = overlay.current;
    if (a && b) {
      b.scrollTop = a.scrollTop;
      b.scrollLeft = a.scrollLeft;
    }
  }
  useLayoutEffect(() => {
    const a = editor.current,
      b = overlay.current,
      mark = b?.querySelector("mark");
    if (!a || !b || !mark) return;
    if (!focus) {
      if (
        mark.offsetTop < a.scrollTop ||
        mark.offsetTop + 20 > a.scrollTop + a.clientHeight
      )
        a.scrollTop = Math.max(0, mark.offsetTop - 24);
      if (
        mark.offsetLeft < a.scrollLeft ||
        mark.offsetLeft + mark.offsetWidth > a.scrollLeft + a.clientWidth
      )
        a.scrollLeft = Math.max(0, mark.offsetLeft - 40);
    }
    align();
  }, [range, open, focus]);
  function openPanel(which: "cases" | "graph") {
    useSession.getState().pauseForInput();
    display(which);
  }
  function close(replay = false) {
    if (replay) setExpanded(true);
    display(undefined);
    const s = useSession.getState();
    if (
      !replay &&
      s.auto &&
      !s.busy &&
      !s.history.events.length &&
      !s.error &&
      s.source.trim()
    )
      void s.run(true);
  }

  function example(index: number) {
    const item = examples[index];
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
        <button
          className="case-button"
          disabled={busy}
          onClick={() => openPanel("cases")}
        >
          テストケース
        </button>
        {graph && (
          <button
            className="case-button"
            disabled={busy}
            onClick={() => openPanel("graph")}
          >
            {graph.tree ? "木" : "グラフ"} · {graph.n} 頂点
          </button>
        )}
        <select
          aria-label="標準入力の例"
          title="自由入力にコードと入力例を読み込む"
          value=""
          onChange={(e) => example(Number(e.target.value))}
        >
          <option value="" disabled>
            入力例を開く
          </option>
          {examples.map(({ title }, i) => (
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
          <div className="stdin-field">
            <pre aria-hidden="true" ref={overlay}>
              {range ? (
                <>
                  {stdin.slice(0, range.start)}
                  <mark>{stdin.slice(range.start, range.end)}</mark>
                  {stdin.slice(range.end)}
                  {"\n"}
                </>
              ) : null}
            </pre>
            <textarea
              ref={editor}
              onScroll={align}
              onFocus={() => editing(true)}
              onBlur={() => editing(false)}
              spellCheck={false}
              aria-label="標準入力データ"
              aria-invalid={tooLarge}
              placeholder="入力を貼り付けて F5 で実行"
              value={stdin}
              onChange={(e) => edit(source, e.target.value)}
            />
          </div>
          <div className="stdin-note">
            {reads.length > 0 && (
              <div className="read-nav">
                <button
                  aria-label="前の読み取り"
                  disabled={at <= 1}
                  onClick={() => useSession.getState().seek(reads[at - 2].step)}
                >
                  ◀
                </button>
                <button
                  disabled={!range}
                  title="読み取り位置に移動"
                  onClick={() => useSession.getState().seek(range.step)}
                >
                  読込 {at}/{reads.length}
                  {line !== undefined ? " ・ " + line + " 行目" : ""}
                </button>
                <button
                  aria-label="次の読み取り"
                  disabled={at >= reads.length}
                  onClick={() => useSession.getState().seek(reads[at].step)}
                >
                  ▶
                </button>
              </div>
            )}
            最大 32 KiB ・ 履歴 JSON に入力も保存されます
          </div>
        </>
      )}
      {panel === "cases" && <Cases close={close} />}
      {panel === "graph" && graph && (
        <GraphPreview graph={graph} close={() => close()} line={line} />
      )}
    </div>
  );
}
