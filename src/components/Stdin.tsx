import { Cases } from "./Cases";
import { Structures } from "./Structures";
import { structures } from "../editor/structures";
import { ChangeSearch } from "./ChangeSearch";
import { Scale } from "./Scale";
import { BoardPreview, TablePreview } from "./TraceMaps";
import { gridInput, dpTables, destination } from "../editor/traceMaps";
import { workExamples } from "../editor/workExamples";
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

const examples = [
  ...inputExamples,
  ...labExamples,
  ...workExamples,
  {
    title: "最小コストの DP 経路",
    stdin: "4\n1 3 2 5\n2 1 2 1\n4 1 1 4\n3 2 1 1\n",
    source: `use proconio::input;
fn main() {
    input! { n: usize, cost: [[i64; n]; n] }
    let mut dp = vec![vec![0; n]; n];
    dp[0][0] = cost[0][0];
    for i in 1..n {
        dp[i][0] = dp[i-1][0] + cost[i][0];
        dp[0][i] = dp[0][i-1] + cost[0][i];
    }
    for i in 1..n {
        for j in 1..n {
            dp[i][j] = dp[i-1][j].min(dp[i][j-1]) + cost[i][j];
        }
    }
    println!("{}", dp[n-1][n-1]);
}
`,
  },
  {
    title: "大規模実行 · 配列の合計",
    stdin: "5\n1 2 3 4 5\n",
    source: `use proconio::input;

fn main() {
    input! { n: usize, a: [i64; n] }
    let mut sum = 0;
    for i in 0..n {
        sum += a[i];
    }
    println!("{}", sum);
}
`,
  },
  {
    title: "二次元配列 · 隣接行列",
    stdin: "4\n0 1 0 1\n1 0 1 0\n0 1 0 0\n1 0 0 0\n",
    source: `use proconio::input;

fn main() {
    input! { n: usize, a: [[usize; n]; n] }
    let mut degree = 0;
    for i in 0..n {
        degree += a[0][i];
    }
    println!("{}", degree);
}
`,
  },
];
type Panel =
  "cases" | "graph" | "board" | "dp" | "scale" | "changes" | "structures";
export function Stdin() {
  const { source, sample, inputs, drafts, edit, load, history, step, busy } =
    useSession();
  const stdin = inputs[sample];
  const [expanded, setExpanded] = useState<boolean>();
  const open =
    expanded ?? (stdin.length > 0 || /\b(?:input\s*!|stdin\s*\()/.test(source));
  const bytes = useMemo(() => byteLength(stdin), [stdin]);
  const tooLarge = bytes > maxBytes;
  const [panel, display] = useState<Panel>();
  const grid = useMemo(
    () => (!tooLarge ? gridInput(stdin) : undefined),
    [tooLarge, stdin],
  );
  const tables = useMemo(() => dpTables(history.events), [history]);
  const inferred = useMemo(
    () => structures(history.events, source),
    [history, source],
  );
  const [target, point] = useState<ReturnType<typeof destination>>();
  useLayoutEffect(() => point(undefined), [history]);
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
  function openPanel(which: Panel) {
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
        <button
          className="case-button"
          disabled={busy || !history.events.length}
          onClick={() => openPanel("changes")}
        >
          変更検索
        </button>
        {!!inferred.length && (
          <button
            className="case-button"
            disabled={busy}
            onClick={() => openPanel("structures")}
          >
            構造 · {inferred[0].kind}
          </button>
        )}
        <button
          className="case-button"
          disabled={busy}
          onClick={() => openPanel("scale")}
        >
          大規模実行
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
        {grid && (
          <button
            className="case-button"
            disabled={busy}
            onClick={() => openPanel("board")}
          >
            盤面 · {grid.h}×{grid.w}
          </button>
        )}
        {!!tables.length && (
          <button
            title="同じ配列の遷移を実行履歴から推定"
            className="case-button"
            disabled={busy}
            onClick={() => openPanel("dp")}
          >
            DP 推定 · {tables[0].name}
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
              onClick={(e) => {
                const a = e.currentTarget;
                if (a.selectionStart !== a.selectionEnd) return;
                const pos = a.selectionStart;
                const at = stdin.includes("\r")
                  ? (Array.from(stdin.matchAll(/\r\n|[\s\S]/g))[pos]?.index ??
                    stdin.length)
                  : pos;
                const to =
                  destination(stdin, history.events, reads, at) ??
                  (at
                    ? destination(stdin, history.events, reads, at - 1)
                    : undefined);
                point(to);
                if (to) useSession.getState().seek(to.step);
              }}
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
            {target ? (
              <button
                className="destination"
                onClick={() => useSession.getState().seek(target.step)}
              >
                格納先 <strong>{target.label}</strong> ・ #{target.step}
              </button>
            ) : reads.length ? (
              "値をクリックして格納先へ"
            ) : (
              "最大 32 KiB ・ 履歴 JSON に入力も保存されます"
            )}
          </div>
        </>
      )}
      {panel === "cases" && <Cases close={close} />}
      {panel === "changes" && <ChangeSearch close={() => close()} />}
      {panel === "structures" && inferred.length > 0 && (
        <Structures items={inferred} close={() => close()} />
      )}
      {panel === "scale" && (
        <Scale source={source} stdin={stdin} close={() => close()} />
      )}
      {panel === "board" && grid && (
        <BoardPreview rows={grid.rows} close={() => close()} />
      )}
      {panel === "dp" && tables.length > 0 && (
        <TablePreview tables={tables} close={() => close()} />
      )}
      {panel === "graph" && graph && (
        <GraphPreview graph={graph} close={() => close()} line={line} />
      )}
    </div>
  );
}
