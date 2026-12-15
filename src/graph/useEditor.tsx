import { useRef, useState } from "react";
import type { Point, Edge } from "../visualization/graphLayout";
import type { Graph } from "./search";
import { place, removeVertex, connect } from "./edit";
import { Undo2 } from "lucide-react";
const tools = { move: "移動", add: "＋ 頂点", link: "＋ 辺", remove: "削除" };
export function useEditor(
  graph: Graph,
  setGraph: (g: Graph) => void,
  reset: () => void,
) {
  const [tool, setTool] = useState<keyof typeof tools>("move");
  const [first, select] = useState<number>();
  const [edge, focus] = useState<Edge>();
  const [weight, input] = useState("1"),
    [directed, orient] = useState(false);
  const [undo, save] = useState<Graph[]>([]);
  const [error, report] = useState("");
  const drag = useRef<
    { original: Graph; vertex: number; changed: boolean } | undefined
  >(undefined);
  function clear() {
    select(undefined);
    focus(undefined);
    report("");
  }
  function remember(g: Graph) {
    save((stack) => [...stack.slice(-39), g]);
  }
  function change(g: Graph) {
    remember(graph);
    reset();
    clear();
    setGraph(g);
  }
  function attempt(f: () => Graph) {
    try {
      change(f());
    } catch (e) {
      report((e as Error).message);
    }
  }
  function vertex(i: number) {
    if (tool === "remove") attempt(() => removeVertex(graph, i));
    if (tool === "link") {
      if (first === undefined) {
        clear();
        select(i);
      } else if (first === i) clear();
      else attempt(() => connect(graph, first, i, directed, Number(weight)));
    }
  }
  function pick(e: Edge) {
    if (tool === "remove") {
      attempt(() => connect(graph, e.a, e.b, e.directed, null));
      return;
    }
    clear();
    setTool("move");
    focus(e);
    input(String(e.weight));
  }
  function begin(i: number) {
    clear();
    drag.current = { original: graph, vertex: i, changed: false };
  }
  function move(p: Point) {
    const d = drag.current;
    if (!d) return;
    try {
      const next = place(d.original, p, d.vertex);
      d.changed = true;
      reset();
      report("");
      setGraph(next);
    } catch (e) {
      report((e as Error).message);
    }
  }
  function finish() {
    if (drag.current?.changed) remember(drag.current.original);
    drag.current = undefined;
    report("");
  }
  const hint = edge
    ? "重みを変更して「適用」"
    : tool === "move"
      ? "頂点をドラッグして移動・辺をクリックして重みを変更"
      : tool === "add"
        ? "空いている場所をクリック"
        : tool === "link"
          ? first === undefined
            ? "始点と終点を順にクリック"
            : "頂点 " + first + " からつなぐ頂点を選択"
          : "頂点または辺をクリックして削除";
  const toolbar = (
    <>
      <span className="g-tools">
        {Object.entries(tools).map(([key, name]) => (
          <button
            key={key}
            aria-pressed={key === tool}
            onClick={() => {
              clear();
              setTool(key as keyof typeof tools);
            }}
          >
            {name}
          </button>
        ))}
      </span>
      {(tool === "link" || edge) && (
        <>
          {tool === "link" ? (
            <label>
              <input
                type="checkbox"
                checked={directed}
                onChange={(e) => orient(e.target.checked)}
              />
              片方向
            </label>
          ) : (
            edge && (
              <span>
                {edge.a}
                {edge.directed ? " → " : " ↔ "}
                {edge.b}
              </span>
            )
          )}
          <label>
            重み{" "}
            <input
              type="number"
              min={1}
              max={99}
              value={weight}
              onChange={(e) => {
                report("");
                input(e.target.value);
              }}
            />
          </label>
          {edge && (
            <button
              onClick={() =>
                attempt(() =>
                  connect(graph, edge.a, edge.b, edge.directed, Number(weight)),
                )
              }
            >
              適用
            </button>
          )}
        </>
      )}
      <span className="spacer" />
      <button
        disabled={!undo.length}
        title="元に戻す"
        onClick={() => {
          reset();
          clear();
          setGraph(undo.at(-1)!);
          save(undo.slice(0, -1));
        }}
      >
        <Undo2 size={15} />
        元に戻す
      </button>
    </>
  );
  return {
    tool,
    first,
    edge,
    vertex,
    pick,
    begin,
    move,
    finish,
    add: (p: Point) => attempt(() => place(graph, p)),
    toolbar,
    change,
    error,
    report,
    hint,
  };
}
export type Editor = ReturnType<typeof useEditor>;
