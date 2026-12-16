import { useState } from "react";
import { Diagram } from "../graph/Diagram";
import { useEditor } from "../graph/useEditor";
import { search, type Graph } from "../graph/search";
import { useSession } from "../store";
import { samples, scratch } from "../samples";
import { execute } from "../engine";
import { generate } from "./generate";
export const seed: Graph = {
  points: [
    { x: 250, y: 44 },
    { x: 118, y: 144 },
    { x: 375, y: 144 },
    { x: 60, y: 232 },
    { x: 190, y: 232 },
  ],
  weights: [
    0, 1, 1, 0, 0, 1, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0,
  ],
  start: 0,
  goal: 4,
};
export function Construct({
  done,
  lock,
}: {
  done: () => void;
  lock: (b: boolean) => void;
}) {
  const [graph, set] = useState(seed),
    [tree, select] = useState(true),
    [busy, wait] = useState(false);
  const editor = useEditor(
    graph,
    (g) => set({ ...g, start: 0, goal: g.points.length - 1 }),
    () => {},
  );
  let code = "",
    error = "";
  try {
    code = generate(graph, tree);
  } catch (e) {
    error = (e as Error).message;
  }
  async function apply() {
    const s = useSession.getState();
    if (
      ((s.drafts[scratch] !== samples[scratch].source &&
        s.drafts[scratch] !== code) ||
        s.inputs[scratch]) &&
      !window.confirm(
        "自由入力の下書きと標準入力を生成したコードで置き換えますか？",
      )
    )
      return;
    lock(true);
    wait(true);
    try {
      const r = await execute(code);
      if ("Err" in r) throw Error(r.Err.message);
      const step = r.Ok.find((e) => e.kind === "ArrayCreated")?.step ?? 0;
      s.restore({ source: code, events: r.Ok, focus: s.focus, step });
      done();
    } catch (e) {
      editor.report(String(e));
    } finally {
      lock(false);
      wait(false);
    }
  }
  return (
    <>
      <div className="studio-row">
        <h3>図からコードを生成</h3>
        <select
          aria-label="生成するコード"
          value={Number(tree)}
          onChange={(e) => {
            select(!!+e.target.value);
            editor.report("");
          }}
        >
          <option value="1">木 ・ 全方位 DP</option>
          <option value="0">グラフ ・ ダイクストラ法</option>
        </select>
        <button onClick={() => editor.change(seed)}>初期の木</button>
        <button
          onClick={() =>
            editor.change({
              start: 0,
              goal: 0,
              points: [{ x: 250, y: 55 }],
              weights: [0],
            })
          }
        >
          頂点 0 だけにする
        </button>
      </div>
      <fieldset disabled={busy} className="builder">
        <div>
          <div className="studio-row g-setup">{editor.toolbar}</div>
          <p>{editor.hint}</p>
          <Diagram
            id="作図"
            graph={graph}
            frame={search(graph, "dijkstra")[0]}
            ms={0}
            editor={editor}
          />
          <p>
            {tree
              ? "根は頂点 0 です。生成時に親が先に来る順に番号を振り直します。元の番号はコードの先頭に記載します。"
              : "頂点 0 から頂点 " +
                graph.goal +
                " までの最短距離を求めます。到達できない場合は −1 です。"}
          </p>
        </div>
        <div>
          <p>生成する Rust コード</p>
          <textarea aria-label="生成内容" readOnly rows={14} value={code} />
          {(editor.error || error) && (
            <p role="alert">{editor.error || error}</p>
          )}
          <button disabled={!code || busy} onClick={apply}>
            自由入力に反映して実行
          </button>
        </div>
      </fieldset>
    </>
  );
}
