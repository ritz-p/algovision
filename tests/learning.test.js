import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { traversal } from "../src/visualization/traversal";
import { phase } from "../src/visualization/Pseudo";
import { predicted } from "../src/studio/Theory";
import { sorts, program, replay } from "../src/comparison/runner";
const source = (id) => samples.find((s) => s.file === id + ".rs").source;
function recorded(input) {
  return JSON.parse(
    execFileSync(
      "cargo",
      [
        "run",
        "-q",
        "-p",
        "rust-engine",
        "--example",
        "trace",
        "--",
        "--recorded",
      ],
      { input, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
    ),
  );
}
function run(input) {
  const data = recorded(input);
  if (data.Err) throw Error(data.Err.message);
  const h = new History(data.Ok);
  const vars = h.at(data.Ok.length).vars;
  return {
    h,
    get: (k) => vars.find((v) => v.name === k)?.value,
    output: data.Ok.findLast((e) => e.kind === "Output")?.text,
  };
}
it("追加教材の出力と専用図が一致する", () => {
  for (const [id, out] of Object.entries({
    independent: "最大サイズ 2 / ビット集合 5",
    mst_edges: "3 本 / 採用回数 [2, 2, 2, 3, 0]",
    mincut: "最大流 9 / カット容量 9",
    beats: "区間和 25",
    lichao: "[1, 3, 5, 5, 5, 4, 2, 0]",
    xortrie: "最大 XOR 6 / 相手 4",
    bwt: "[1, 3, 3, 2, 0, 1, 1]",
    fmindex: "一致 2 件 / SA[2..4]",
    sais: "[8, 7, 5, 3, 1, 0, 6, 4, 2]",
    jordan: "[1, 2, 3]",
    dlog: "指数 7",
    primitive: "[3, 5, 6, 7, 10, 11, 12, 14]",
  })) {
    const code = source(id),
      { h, output } = run(code);
    expect(output, id).toContain(out);
    const views = infer(code, h.events);
    expect(views.primary.fields.atlas, id).toBe(id);
    if (id === "sais")
      expect(views.frames.get("induce").primary.fields.sa).toBe("sa");
  }
}, 30000);
it("異なる入力でも順序と区間和を再計算する", () => {
  for (const a of [
    [1, 0],
    [2, 2, 1, 1, 0],
    [2, 1, 2, 1, 2, 1, 0],
    [1, 1, 1, 1, 0],
  ]) {
    const code = source("sais").replace(
      "[2,1,3,1,3,1,3,1,0]",
      JSON.stringify(a),
    );
    expect(run(code).get("sa")).toEqual(
      a
        .map((_, i) => i)
        .sort((x, y) => a.slice(x).join("").localeCompare(a.slice(y).join(""))),
    );
  }
  const t = run(
    source("beats").replace(
      "[0,8,7],[1,6,4],[2,8,3]",
      "[0,8,5],[2,6,2],[0,1,0]",
    ),
  );
  expect(t.get("sum")[1]).toBe(17);
}, 15000);
it("行の添字に使う取り出し元を追い、無関係の表やキューは除外する", () => {
  const bfs = `fn main(){
let roads=[[0,1,1],[0,0,1],[0,0,0]];
let mut todo=vec![0];
let mut mark=vec![1,0,0];
while todo.len()>0{
let tmp=todo.remove(0);let a=tmp;
for b in 0..3{if roads[a][b]==1 && mark[b]==0{mark[b]=1;todo.push(b);}}
}
}`;
  for (const [method, src] of [
    ["bfs", bfs],
    ["dfs", bfs.replace("remove(0)", "remove(todo.len()-1)")],
  ]) {
    const events = run(src).h.events.map((e) => ({ ...e, hint: undefined }));
    expect(traversal(events)?.fields).toMatchObject({
      method,
      current: "a",
      frontier: "todo",
    });
    expect(infer(src, events).primary.fields.method).toBe(method);
  }
  expect(
    traversal(run(bfs.replace("roads[a]", "roads[0]")).h.events),
  ).toBeUndefined();
});
it("末尾からの DP と単純なコピーを区別する", () => {
  const src =
    "fn main(){let mut costs=[0,0,0,1,1];let mut i=3;while i>0{i-=1;costs[i]=costs[i+1]+costs[i+2];}}";
  const spec = (s) => infer(s, run(s).h.events).primary?.fields.method;
  expect(spec(src)).toBe("backward");
  expect(spec(src.replace("+costs[i+2]", ""))).not.toBe("backward");
});
it("移動と借用はステップに追従し、巻き戻しても履歴を汚さない", () => {
  const { h } = run(source("ownership"));
  const move = h.events.find((e) => e.flow?.moved),
    call = h.events.find((e) => e.kind === "FunctionEntered");
  expect(h.at(move.step).vars[0].movedTo).toBe("owner");
  expect(h.at(move.step - 1).vars[0].movedTo).toBeUndefined();
  expect(call.flow.args[0].borrow).toMatchObject({
    name: "owner",
    mutable: true,
  });
  expect(phase(h.events.find((e) => e.kind === "ArrayWrite"))).toBe(4);
});
it("3 種の整列で順序別に比較回数を実測する", () => {
  for (let i = 0; i < 3; i++)
    for (const asc of [true, false]) {
      const code = program(
        i,
        Array.from({ length: 8 }, (_, j) => (asc ? j : 8 - j)),
      );
      expect(replay(run(code).h.events).points.at(-1).comparisons).toBe(
        predicted(8, sorts[i].file === "insertion_sort.rs", asc),
      );
    }
}, 15000);
it("逆再生で条件停止、再開、先頭停止し、交換後も元の初期入力を変更する", async () => {
  vi.stubGlobal("localStorage", {});
  try {
    const { useSession: s } = await import("../src/store");
    const { editCell, replaceCells } = await import("../src/studio/Direct");
    const src = source("bubble_sort"),
      { h } = run(src);
    const n = h.events.length;
    s.setState({
      history: h,
      source: src,
      step: n,
      speed: 0,
      sample: 0,
      hits: [9, 15],
      breaks: [[]],
      disabledRules: [false],
    });
    s.getState().rewind();
    s.getState().tick();
    expect(s.getState().step).toBe(15);
    expect(s.getState().playing).toBe(false);
    s.setState({ hits: [], speed: 1, focus: false });
    s.getState().rewind();
    s.getState().tick();
    expect(s.getState().step).toBe(14);
    s.getState().rewind();
    expect(s.getState().playing).toBe(false);
    s.setState({ speed: 0 });
    s.getState().rewind();
    s.getState().tick();
    expect(s.getState().step).toBe(0);
    expect(s.getState().playing).toBe(false);
    s.setState({ step: n });
    editCell("arr", 0, 0);
    expect(
      replaceCells(
        {
          source: src,
          name: "arr",
          indexes: [h.at(n).vars[0].keys[0]],
          value: 1,
        },
        9,
      ),
    ).toContain("[5, 3, 8, 9, 2]");
  } finally {
    vi.unstubAllGlobals();
  }
});
