import { expect, it, describe } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History } from "../src/playback/history";
import { jump, stops } from "../src/playback/focus";
import {
  edgesFor,
  positions,
  inPath,
  graphLayout,
  blocked,
} from "../src/visualization/graphLayout";
import {
  overlay,
  recentReads,
  preview,
  changes,
  arrayFocus,
} from "../src/visualization/model";
import { infer } from "../src/visualization/infer";
function trace(name) {
  const sample = samples.find((s) => s.file === name + ".rs");
  const events = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace"],
      { input: sample.source, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  const h = new History(events),
    spec = infer(sample.source, events).primary;
  return {
    h,
    events,
    spec,
    at: (n) => overlay(h.at(n).vars, spec),
    target: (n) => h.at(n).vars.find((v) => v.name === spec.name),
  };
}
describe("可視化と履歴", () => {
  it("全サンプルで表示指定なしに主対象を推定する", () => {
    const expected = {
      condense: "graph",
      twosat: "graph",
      lcp: "cells",
      jumpdp: "cells",
      sos: "cells",
      cht: "cells",
      divide_dp: "grid",
      egcd: "cells",
      miller: "cells",
      rho: "cells",
      ntt: "cells",
      linkcut: "tree",
      methods: "record",
      diameter: "graph",
      centroid: "graph",
      offline: "grid",
      fibheap: "tree",
      pairheap: "tree",
      intervaltree: "grid",
      profile: "grid",
      recover: "grid",
      chancegame: "grid",
      zsearch: "cells",
      myers: "cells",
      wildcard: "grid",
      karatsuba: "cells",
      rankmat: "grid",
      congruence: "grid",
      idastar: "graph",
      beam: "graph",
      mcts: "tree",
      hungarian: "grid",
      arborescence: "graph",
      stable: "grid",
      tarjan: "graph",
      dominators: "graph",
      blossom: "graph",
      sqrtblocks: "bars",
      mo: "cells",
      kth: "cells",
      distances: "tree",
      probability: "grid",
      expected: "cells",
      runs: "cells",
      lyndon: "cells",
      rotation: "cells",
      determinant: "grid",
      generalcrt: "cells",
      minimax: "tree",
      calipers: "grid",
      halfplanes: "grid",
      inside: "grid",
      independent: "graph",
      mst_edges: "grid",
      mincut: "graph",
      beats: "cells",
      lichao: "tree",
      xortrie: "grid",
      bwt: "cells",
      fmindex: "cells",
      sais: "cells",
      jordan: "grid",
      dlog: "cells",
      primitive: "cells",
      ownership: "bars",
      pipeline: "grid",
      edmonds: "grid",
      push_relabel: "grid",
      yen: "graph",
      splay: "linked",
      bplus: "grid",
      wavelet: "grid",
      persistent_uf: "grid",
      rabin: "cells",
      suffix_tree: "tree",
      pal_tree: "tree",
      digit_sum: "grid",
      bitset: "grid",
      reroot: "tree",
      knuth: "grid",
      delaunay: "grid",
      voronoi: "grid",
      sweep: "grid",
      branches: "grid",
      johnson: "grid",
      bidir: "graph",
      hopcroft: "grid",
      persistent: "cells",
      sparse: "grid",
      skiplist: "grid",
      boyer: "cells",
      automaton: "grid",
      edit_distance: "grid",
      matrix_power: "cells",
      crt: "cells",
      gauss: "grid",
      priority: "heap",
      cuts: "graph",
      euler: "graph",
      zero_one: "graph",
      treap: "linked",
      hld: "tree",
      btree: "grid",
      interval: "grid",
      digits: "grid",
      treedp: "tree",
      gcd: "cells",
      sieve: "cells",
      power: "cells",
      fft: "cells",
      subset: "cells",
      queens: "cells",
      sudoku: "grid",
      radix: "bars",
      counting: "bars",
      shell: "bars",
      memo: "calls",
      mincost: "graph",
      matching: "graph",
      lca: "grid",
      bitdp: "cells",
      hull: "grid",
      intersection: "grid",
      closest: "grid",
      manacher: "cells",
      suffix: "cells",
      aho: "grid",
      scc: "graph",
      ford: "graph",
      dinic: "graph",
      fenwick: "heap",
      lazy: "heap",
      z_algorithm: "cells",
      rolling: "cells",
      flow: "flow",
      bubble_sort: "bars",
      selection_sort: "bars",
      insertion_sort: "bars",
      linear: "cells",
      binary: "cells",
      stack: "stack",
      queue: "queue",
      tree: "tree",
      bfs: "graph",
      neighbors: "graph",
      dfs: "graph",
      dijkstra: "graph",
      astar: "graph",
      maze: "maze",
      astar_maze: "maze",
      knapsack: "grid",
      lcs: "grid",
      floyd: "grid",
      trie: "trie",
      segment: "heap",
      chain: "chain",
      red_black: "linked",
      kruskal: "graph",
      kmp: "cells",
      collections: "record",
      avl: "linked",
      bst: "linked",
      heap: "heap",
      union_find: "forest",
      prim: "graph",
      bellman_ford: "graph",
      topological: "graph",
      quick_sort: "calls",
      merge_sort: "calls",
      fibonacci: "calls",
    };
    for (const sample of samples.filter((s) => s.file !== "main.rs")) {
      const id = sample.file.slice(0, -3);
      expect(sample.source).not.toContain("@viz");
      const { spec, h } = trace(id);
      if (expected[id] === "flow") {
        const selected = h.events[preview(h.events, spec) - 1];
        expect(selected.name).toBe("d");
        expect(selected.flow.inputs[0].step).toBe(6);
        continue;
      }
      if (expected[id] === "calls") {
        expect(h.tree.recursive, id).toBe(true);
        continue;
      }
      expect(spec, id).toMatchObject({ origin: "auto", mode: expected[id] });
    }
  }, 120000);
  it("明示指定は実在する変数に限り自動判定よりも優先する", () => {
    const { events, spec } = trace("astar");
    expect(infer("// @viz heat unknown", events).primary).toEqual(spec);
    const manual = infer("// @viz cells dist current=u", events);
    expect(manual.primary).toMatchObject({
      name: "dist",
      mode: "cells",
      origin: "comment",
      fields: { current: "u" },
    });
    expect(manual.byName.get("edges")).toEqual(spec);
  });
  it("A* の候補の評価値と経路を履歴から再生する", () => {
    const { events, at, spec } = trace("astar");
    const middle = at(preview(events, spec));
    expect(middle.current).toBe(4);
    expect(middle.distance[4] + middle.estimate[4]).toBe(7);
    expect(middle.path).toEqual([]);
    expect(at(events.length).path).toEqual([6, 4, 2, 0]);
  });
  it("直線上に別のノードがある場合だけ迂回する", () => {
    const points = [
      { x: 50, y: 30 },
      { x: 50, y: 110 },
      { x: 50, y: 190 },
    ];
    expect(blocked(points, 0, 2)).toBe(true);
    expect(blocked(points, 0, 1)).toBe(false);
  });
  it("検索範囲を実行履歴から復元", () => {
    const { events, at } = trace("binary");
    const e = events.find((e) => e.kind === "Comparison" && e.left);
    expect(e.left.label).toBe("mid");
    expect(at(e.step)).toMatchObject({ lo: 0, hi: 9, current: 4, target: 24 });
    expect(at(events.length)).toMatchObject({ lo: 5, hi: 7, found: 6 });
    expect(arrayFocus(undefined, "data", at(events.length), 0).outside).toBe(
      true,
    );
  }, 60000);
  it("両端の削除と要素 ID", () => {
    for (const name of ["queue", "stack"]) {
      const { events, target } = trace(name);
      const e = events.find(
        (e) =>
          e.kind === "ArrayRemove" ||
          (e.kind === "ArrayWrite" && e.value === null),
      );
      expect(changes(target(e.step), e)).toMatchObject({
        added: false,
        value: name === "queue" ? 10 : 50,
      });
      expect(target(e.step).keys).toEqual(
        name === "queue"
          ? target(e.step - 1).keys.slice(1)
          : target(e.step - 1).keys.slice(0, -1),
      );
    }
  });
  it("探索経路と辺はプログラムの変数から決まる", () => {
    const { at, events, target } = trace("bfs");
    const path = at(events.length).path;
    expect(path).toEqual([6, 4, 1, 0]);
    expect(inPath(path, 1, 4)).toBe(true);
    const data = target(events.length);
    const edges = edgesFor(data.value, false, data.cols);
    expect(edges.length).toBe(7);
    const { points } = graphLayout(7, edges);
    expect(points[6].x).toBeGreaterThan(points[4].x);
    expect(points[1].x).toBe(points[2].x);
    expect(edges.every((e) => !e.directed)).toBe(true);
    expect(edgesFor([0, 3, 0, 0], false, 2)).toEqual([
      { a: 0, b: 1, weight: 3, directed: true },
    ]);
    expect(positions(7, true, 400, 240)[0].x).toBe(200);
  });
  it("迷路を巻き戻して要点再生を再開", () => {
    const { events, spec, at } = trace("maze");
    const points = stops(events, spec);
    const p = preview(events, spec);
    expect(points.length).toBeLessThan(events.length / 5);
    expect(jump(points, jump(points, p, 1), -1)).toBe(p);
    expect(at(p).path).toEqual([]);
    expect(at(events.length).path).toHaveLength(11);
    expect(at(events.length).distance[34]).toBe(10);
    expect(jump(points, 0, -1)).toBe(0);
    expect(points.at(-1)).toBe(events.length);
  });
  it("DP 表の個別セルを復元", () => {
    const { events, target } = trace("knapsack");
    const last = target(events.length);
    expect(last.cols).toBe(9);
    expect(last.value[44]).toBe(12);
    expect(last.previous[44]).toBe(0);
    const write = events.findLast(
      (e) => e.kind === "ArrayWrite" && e.name === "dp",
    );
    expect([...recentReads(events, write, "dp")].sort()).toEqual([30, 35]);
  });
});
it("新しい教材は実行結果と専用ビューが一致する", () => {
  for (const [id, answer] of Object.entries({
    branches: "3 10",
    johnson: "[[0, 3, 1, 3], [1, 0, -2, 0], [3, 6, 0, 2], [1, 4, 2, 0]]",
    bidir: "距離 3 合流 1",
    hopcroft: "4 [1, 0, 3, 2]",
    persistent: "各版の和 [0, 5, 12, 10]",
    sparse: "最小値 2",
    skiplist: "探索 [4, 6, 8] 発見 true",
    boyer: "一致 [4, 7]",
    automaton: "状態数 7 部分文字列 13",
    edit_distance: "距離 3 逆順 [3, 0, 2, 0, 3, 0]",
    matrix_power: "[34, 21, 21, 13]",
    crt: "x = 23 (mod 105)",
    gauss: "解 [1, 2, 3]",
  })) {
    const { spec, events } = trace(id);
    if (id !== "branches") expect(spec.fields.atlas, id).toBe(id);
    expect(events.find((e) => e.kind === "Output").text, id).toBe(answer);
  }
}, 60000);
