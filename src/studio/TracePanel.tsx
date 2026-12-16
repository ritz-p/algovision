import { useState, useMemo } from "react";
import { useSession } from "../store";
import { producer, live } from "../inspector/flow";
import { causalPath } from "../playback/path";
import { labels, detail } from "../playback/describe";
import { format } from "../playback/types";
import type { CallNode } from "../playback/calls";

export function TracePanel({ done }: { done: () => void }) {
  const { history, source, step, seek, selection: pin } = useSession();
  const selection = pin && "name" in pin ? pin : undefined;
  const vars = live(history.at(step));
  const [idx, pick] = useState(() =>
    Math.max(
      0,
      vars.findIndex(
        (v) => v.name === selection?.name && v.scope === selection.scope,
      ),
    ),
  );
  const [cell, select] = useState(selection?.index ?? 0);
  const [count, more] = useState(80),
    [branch, filter] = useState(false);
  const v = vars[idx];
  const origin = v && producer(v, Array.isArray(v.value) ? cell : undefined);
  const result = useMemo(
    () => causalPath(history, origin ? [origin] : []),
    [history, origin?.step, origin?.arg, origin?.index],
  );
  const points = result.points
    .filter(
      (i) =>
        !branch ||
        ["ConditionEvaluated", "Comparison"].includes(
          history.events[i - 1].kind,
        ),
    )
    .reverse();
  if (!v) return <p>変数が作られた後のステップで開いてください。</p>;
  const lines = source.split("\n");
  return (
    <>
      <h3>現在値の原因を逆引き ・ ステップ {step}</h3>
      <div className="studio-row">
        <select
          aria-label="追跡する変数"
          value={idx}
          onChange={(e) => {
            pick(Number(e.target.value));
            select(0);
            more(80);
          }}
        >
          {vars.map((x, i) => (
            <option key={i} value={i}>
              {x.name} ・ スコープ {x.scope}
            </option>
          ))}
        </select>
        {Array.isArray(v.value) ? (
          <select
            aria-label="追跡する要素"
            value={cell}
            onChange={(e) => select(Number(e.target.value))}
          >
            {v.value.map((x, i) => (
              <option key={i} value={i}>
                [{i}] = {x}
              </option>
            ))}
          </select>
        ) : (
          <strong>{format(v.value)}</strong>
        )}
        <label>
          <input
            type="checkbox"
            checked={branch}
            onChange={(e) => filter(e.target.checked)}
          />{" "}
          比較と分岐だけ
        </label>
      </div>
      <p>
        {points.length} 件　
        {result.partial ? "記録上限のため一部を表示" : "新しい順に表示"}
        。値の生成に関わった操作を選ぶとその時点に戻れます。
      </p>
      <div className="debug-list">
        {points.slice(0, count).map((i) => {
          const e = history.events[i - 1];
          return (
            <button
              key={i}
              onClick={() => {
                seek(i);
                done();
              }}
            >
              <b>
                #{i} ・ {e.line} 行　{labels[e.kind]}
              </b>
              　{detail(e)}
              <br />
              <code>{lines[e.line - 1]?.trim()}</code>
            </button>
          );
        })}
        {count < points.length && (
          <button onClick={() => more(count + 80)}>さらに表示</button>
        )}
      </div>
    </>
  );
}

export function CallPanel({ done }: { done: () => void }) {
  const { step, history, seek } = useSession();
  const nodes = history.tree.nodes;
  const active = history.at(step).calls.at(-1)?.entry.id;
  const [id, pick] = useState(active ?? nodes[0]?.entry.id);
  const node = history.tree.ids.get(id);
  if (!node) return <p>関数を呼ぶ例を実行してください。</p>;
  const label = (n: CallNode) => "#" + n.entry.id + "　" + detail(n.entry);
  const parent = history.tree.ids.get(node.entry.parent);
  const end = node.exit?.step ?? history.events.length;
  const at = Math.max(
    node.entry.step,
    Math.min(step, node.exit ? end - 1 : end),
  );
  const get = (i: number) => {
    const s = history.at(i),
      k = s.calls.findIndex((c) => c.entry.id === id);
    return k < 0 ? [] : (s.calls[k + 1]?.caller ?? s.vars);
  };
  const before = get(at),
    final = get(node.exit ? end - 1 : end);
  const visit = (i: number) => {
    seek(i);
    done();
  };
  return (
    <>
      <h3>呼び出しと部分問題</h3>
      <select
        aria-label="関数の呼び出し"
        style={{ maxWidth: "100%" }}
        value={id}
        onChange={(e) => pick(Number(e.target.value))}
      >
        {nodes.map((n) => (
          <option key={n.entry.id} value={n.entry.id}>
            {label(n)}
          </option>
        ))}
      </select>
      <div className="studio-row">
        {parent && (
          <button onClick={() => pick(parent.entry.id)}>
            親へ　#{parent.entry.id}
          </button>
        )}
        <button onClick={() => visit(node.entry.step)}>
          開始 #{node.entry.step}
        </button>
        <button onClick={() => visit(end)}>
          {node.exit ? "復帰" : "中断"} #{end}　
          {node.exit ? detail(node.exit) : ""}
        </button>
      </div>
      <h3>局所変数 ・ 引数</h3>
      <pre>
        {[
          ...new Map(
            [...before, ...final].map((v) => [v.scope + "/" + v.name, v]),
          ).values(),
        ]
          .map((v) => {
            const show = (vars: typeof before) => {
              const x = vars.find(
                (w) => w.scope === v.scope && w.name === v.name,
              );
              return x ? format(x.value) : "–";
            };
            return (
              v.name +
              "　#" +
              at +
              "　" +
              show(before) +
              "　→　終了直前　" +
              show(final)
            );
          })
          .join("\n") || "変数なし"}
      </pre>
      <h3>子の呼び出し {node.children.length} 件</h3>
      <div className="debug-list">
        {node.children.map((n) => (
          <button key={n.entry.id} onClick={() => pick(n.entry.id)}>
            {label(n)}　→　
            {n.exit?.result != null
              ? format(n.exit.result)
              : n.exit
                ? "()"
                : "中断"}
          </button>
        ))}
      </div>
    </>
  );
}
