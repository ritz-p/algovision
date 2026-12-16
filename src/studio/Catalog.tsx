import { useState, useRef } from "react";
import { Search } from "lucide-react";
import { samples, scratch } from "../samples";
import { useSession } from "../store";
const groups: Record<string, string> = {
  整列: "bubble_sort selection_sort insertion_sort quick_sort merge_sort radix counting shell",
  探索: "linear binary maze astar_maze subset queens sudoku idastar beam mcts minimax",
  グラフ:
    "bfs dfs dijkstra astar union_find bellman_ford prim topological neighbors kruskal floyd scc ford dinic mincost matching cuts euler zero_one johnson bidir hopcroft edmonds push_relabel yen condense twosat independent mst_edges mincut tarjan dominators blossom offline hungarian arborescence stable",
  DP: "knapsack fibonacci lcs bitdp interval digits treedp memo edit_distance digit_sum bitset reroot knuth jumpdp sos cht divide_dp distances probability expected profile recover chancegame",
  文字列:
    "kmp trie z_algorithm rolling manacher suffix aho boyer automaton rabin suffix_tree pal_tree lcp bwt fmindex sais runs lyndon rotation zsearch myers wildcard",
  数学: "gcd sieve power fft matrix_power crt gauss egcd miller rho ntt jordan dlog primitive determinant generalcrt karatsuba rankmat congruence",
  幾何: "hull intersection closest delaunay voronoi sweep calipers halfplanes inside",
  Rust: "flow collections priority branches pipeline methods ownership",
  "木・データ構造":
    "stack queue tree heap bst avl segment chain red_black fenwick lazy lca treap hld btree persistent sparse skiplist splay bplus wavelet persistent_uf linkcut beats lichao xortrie sqrtblocks mo kth diameter centroid fibheap pairheap intervaltree",
};
const basics =
  "bubble_sort selection_sort insertion_sort linear binary stack queue tree bfs dfs maze fibonacci gcd sieve power counting".split(
    " ",
  );
const middle =
  "dijkstra astar astar_maze knapsack quick_sort merge_sort heap union_find bst bellman_ford prim topological neighbors kruskal floyd kmp lcs segment trie chain collections flow scc fenwick rolling bitdp hull intersection cuts euler zero_one interval treedp subset queens sudoku radix shell memo priority branches bidir edit_distance matrix_power crt gauss pipeline rabin jumpdp egcd methods ownership sqrtblocks probability expected minimax inside diameter zsearch wildcard rankmat stable".split(
    " ",
  );
export const catalog = samples.slice(0, scratch).map(({ name, file }, id) => {
  const key = file.slice(0, -3),
    group =
      Object.keys(groups).find((g) => groups[g].split(" ").includes(key)) ??
      "その他";
  return {
    id,
    name,
    file,
    group,
    level: basics.includes(key)
      ? "初級"
      : middle.includes(key)
        ? "中級"
        : "上級",
  };
});
export function filterCatalog(q: string, g: string, l: string) {
  const words = q.normalize("NFKC").toLowerCase().trim().split(/\s+/);
  return catalog.filter(
    (t) =>
      (!g || t.group === g) &&
      (!l || t.level === l) &&
      words.every((w) =>
        [t.name, t.file, t.group, t.level]
          .join(" ")
          .normalize("NFKC")
          .toLowerCase()
          .includes(w),
      ),
  );
}
export function Catalog() {
  const ref = useRef<HTMLDialogElement>(null),
    [q, type] = useState(""),
    [g, group] = useState(""),
    [l, level] = useState("");
  const found = filterCatalog(q, g, l);
  return (
    <>
      <button
        aria-label="教材検索"
        title="カテゴリ・難易度で教材検索"
        onClick={() => {
          useSession.setState({ playing: false });
          ref.current?.showModal();
          ref.current?.querySelector("input")?.focus();
        }}
      >
        <Search size={16} />
      </button>
      <dialog ref={ref} className="studio catalog" aria-label="教材一覧">
        <div className="studio-row">
          <h3>
            教材を探す　{found.length} / {catalog.length}
          </h3>
          <span className="spacer" />
          <button onClick={() => ref.current?.close()}>閉じる</button>
        </div>
        <div className="studio-row">
          <input
            aria-label="キーワード"
            placeholder="名前・ファイル名"
            value={q}
            onChange={(e) => type(e.target.value)}
          />
          <select
            aria-label="カテゴリ"
            value={g}
            onChange={(e) => group(e.target.value)}
          >
            <option value="">全カテゴリ</option>
            {Object.keys(groups).map((k) => (
              <option key={k}>{k}</option>
            ))}
          </select>
          <select
            aria-label="難易度"
            value={l}
            onChange={(e) => level(e.target.value)}
          >
            <option value="">すべての難易度</option>
            {["初級", "中級", "上級"].map((k) => (
              <option key={k}>{k}</option>
            ))}
          </select>
          <button
            onClick={() => {
              type("");
              group("");
              level("");
            }}
          >
            クリア
          </button>
        </div>
        <div className="catalog-results">
          {found.map((t) => (
            <button
              key={t.id}
              onClick={() => {
                ref.current?.close();
                useSession.getState().load(t.id);
              }}
            >
              <span>{t.name}</span>
              <small>
                {t.group}　{t.level}
              </small>
            </button>
          ))}
          {!found.length && <p>条件に合う教材がありません。</p>}
        </div>
      </dialog>
    </>
  );
}
