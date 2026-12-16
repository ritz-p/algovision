import type { Scene } from "./Insights";
export const moreIds = new Set([
  "diameter",
  "centroid",
  "offline",
  "fibheap",
  "pairheap",
  "intervaltree",
  "profile",
  "recover",
  "chancegame",
  "zsearch",
  "myers",
  "wildcard",
  "karatsuba",
  "rankmat",
  "congruence",
  "idastar",
  "beam",
  "mcts",
  "hungarian",
  "arborescence",
  "stable",
]);
const mint = "#63e0c3",
  blue = "#85b4ff",
  orange = "#ffc477",
  dim = "#50678d";
const range = (n: number) =>
  Array.from({ length: Math.max(0, Math.min(n, 1024)) }, (_, i) => i);
export function pathEdge(id: string, path: number[], u: number, v: number) {
  return path.some(
    (x, i) =>
      i > 0 &&
      ((id !== "beam" && x === v && path[i - 1] === u) ||
        ((id === "beam" || id === "diameter") && x === u && path[i - 1] === v)),
  );
}
export function drawMore({
  id,
  read,
  num,
  show,
  text,
  cell,
  line,
  row,
  cols,
}: Scene) {
  let width = 640,
    height = 264;
  const heading = (label: string) => text(width / 2, 20, label, mint, 16);
  const rows = (list: string[][], y: number) =>
    list.forEach(([k, t, p], i) => row(k, t, y + 43 * i, num(p ?? "i")));
  const path = read("path");
  if (
    ["diameter", "centroid", "idastar", "beam", "arborescence"].includes(id)
  ) {
    const n = cols,
      a = read("edges"),
      directed = !["diameter", "centroid"].includes(id);
    const tree = id === "centroid",
      parent = read(tree ? "parent" : "best");
    width = Math.max(width, n * 78);
    const points = range(n).map((i) => ({
      x: width / 2 + width * 0.34 * Math.sin((i * Math.PI * 2) / n),
      y: 146 - 87 * Math.cos((i * Math.PI * 2) / n),
    }));
    heading(
      tree
        ? "橙 = 確定した重心　緑 = 重心の親子関係"
        : id === "arborescence"
          ? "緑 = 最良の入辺　費用 " + show("ans")
          : id === "idastar"
            ? "評価値の上限 " + show("bound") + "　緑 = 現在の経路"
            : id === "beam"
              ? "ビーム幅 " + show("width") + "　橙 = 残した候補"
              : "緑 = 直径の復元　橙 = 探索中",
    );
    a.forEach((w, k) => {
      const u = Math.floor(k / n),
        v = k % n;
      if (!w || (!directed && u >= v)) return;
      const marked = pathEdge(id, path, u, v) || (!tree && parent[v] === u);
      const p = points[u],
        q = points[v];
      if (!p || !q) return;
      line(
        p,
        q,
        marked ? mint : dim,
        directed,
        directed && a[v * n + u] ? 18 : 0,
      );
      if (directed)
        text(
          0.6 * p.x + 0.4 * q.x,
          0.6 * p.y + 0.4 * q.y - 10,
          w,
          marked ? mint : blue,
        );
    });
    if (tree)
      parent.forEach((p, i) => {
        if (points[p] && points[i]) line(points[p], points[i], mint, true, -24);
      });
    points.forEach(({ x, y }, i) =>
      cell(
        "edges",
        i * n,
        x,
        y,
        i,
        38,
        read("keep").includes(i) || read("order").includes(i) || num("u") === i
          ? orange
          : blue,
      ),
    );
    rows(
      tree
        ? [
            ["parent", "重心の親"],
            ["order", "確定順"],
          ]
        : id === "arborescence"
          ? [
              ["parent", "候補"],
              ["best", "最良"],
            ]
          : id === "idastar"
            ? [
                ["limits", "上限"],
                ["path", "経路"],
              ]
            : [
                ["dist", "距離"],
                ["path", id === "beam" ? "逆順" : "経路"],
              ],
      275,
    );
  } else if (id === "fibheap" || id === "pairheap" || id === "mcts") {
    const game = id === "mcts",
      keys = read(game ? "reward" : "keys"),
      parents = read("parent"),
      visits = read("visits"),
      wins = read("wins");
    const nodes = game
      ? range(2 * keys.length).slice(1)
      : range(parents.length).filter((i) => parents[i] !== -2);
    const parent = (i: number) => (game ? Math.floor(i / 2) : parents[i]);
    const levels: number[][] = [];
    nodes.forEach((i) => {
      let d = 0,
        u = i;
      while (nodes.includes(parent(u)) && d < nodes.length) {
        u = parent(u);
        d++;
      }
      (levels[d] ??= []).push(i);
    });
    width = Math.max(width, ...levels.map((a) => a.length * 76 + 50));
    height = 100 + levels.length * 61;
    heading(
      game
        ? "報酬合計 / 訪問回数　橙 = 今回の選択"
        : id === "fibheap"
          ? "値 / 次数　同じ次数の根を併合"
          : "橙 = 根　子を対にして併合",
    );
    const pos: { x: number; y: number }[] = [];
    levels.forEach((level, d) =>
      level.forEach(
        (u, i) =>
          (pos[u] = { x: (width * (i + 0.5)) / level.length, y: 62 + d * 61 }),
      ),
    );
    for (const i of nodes)
      if (pos[parent(i)])
        line(pos[parent(i)], pos[i], game && path.includes(i) ? orange : dim);
    for (const i of nodes)
      cell(
        game ? "visits" : "keys",
        i,
        pos[i].x,
        pos[i].y,
        game
          ? (wins[i] ?? 0) + " / " + (visits[i] ?? 0)
          : id === "fibheap"
            ? keys[i] + " / " + (read("degree")[i] ?? 0)
            : keys[i],
        62,
        (game ? path.includes(i) : parent(i) === -1) ? orange : mint,
      );
    row(
      game ? "reward" : "result",
      game ? "葉の報酬" : "取り出し",
      height - 35,
    );
    if (!game && !nodes.length) row("keys", "入力", 55);
  } else if (id === "intervaltree" || id === "offline") {
    const offline = id === "offline",
      key = offline ? "edges" : "ranges",
      data = read(key),
      n = data.length / cols,
      offset = offline ? 2 : 0;
    const lo = Math.min(0, ...data),
      hi = Math.max(1, ...data, num("r", 0)),
      x = (v: number) => 135 + (430 * (v - lo)) / (hi - lo);
    heading(
      offline
        ? "辺の有効期間 [l, r)　橙 = 現在の区間を覆う"
        : "問い合わせ [" +
            show("l") +
            ", " +
            show("r") +
            "]　緑 = 交差　橙 = 訪問",
    );
    for (let i = 0; i < n; i++) {
      const j = i * cols + offset,
        l = data[j],
        r = data[j + 1],
        y = 61 + 38 * i;
      const c = offline
        ? l <= num("l") && r >= num("r")
          ? orange
          : blue
        : read("hit").includes(i)
          ? mint
          : read("visited").includes(i)
            ? orange
            : dim;
      text(48, y, offline ? data[j - 2] + " ↔ " + data[j - 1] : "#" + i, c);
      line({ x: x(l), y }, { x: x(r), y }, c);
      cell(key, j, x(l) - 14, y, l, 29, c);
      cell(key, j + 1, x(r) + 14, y, r, 29, c);
    }
    rows(
      offline
        ? [
            ["parent", "親"],
            ["ans", "時刻別"],
          ]
        : [
            ["visited", "訪問"],
            ["hit", "交差"],
          ],
      65 + n * 38,
    );
  } else if (
    [
      "profile",
      "recover",
      "chancegame",
      "wildcard",
      "rankmat",
      "congruence",
      "hungarian",
      "stable",
    ].includes(id)
  ) {
    const config: Record<string, [string, string, string[][]]> = {
      profile: ["dp", "処理マス × 境界マスク　各セルは敷き方の数", []],
      recover: ["dp", "集合 × 終点　−1 は未到達", [["path", "逆順"]]],
      chancegame: ["dp", "残り手数 × 距離　橙 = 賭け　緑 = 確実な一歩", []],
      wildcard: [
        "dp",
        "パターン × 本文　1 = 接頭辞が一致",
        [
          ["pat", "パターン"],
          ["text", "本文"],
        ],
      ],
      rankmat: [
        "a",
        "階数 " + show("rank") + "　橙 = ピボット列",
        [["pivots", "ピボット"]],
      ],
      congruence: [
        "a",
        "法 " + show("p") + "　右端は定数項",
        [
          ["inv", "逆元"],
          ["solution", "解"],
        ],
      ],
      hungarian: [
        "cost",
        "行 × 列の費用　橙 = 現在の割当",
        [
          ["u", "行ポテンシャル"],
          ["v", "列ポテンシャル"],
          ["result", "割当"],
        ],
      ],
      stable: [
        "pref",
        "行ごとの希望順　橙 = 保留中の相手",
        [
          ["next", "申込数"],
          ["mate", "相手"],
        ],
      ],
    };
    const [key, title, extra] = config[id],
      a = read(key),
      n = a.length / cols,
      dx = Math.min(68, Math.max(40, 490 / cols));
    width = Math.max(width, dx * cols + 100);
    heading(title);
    const left = (width - cols * dx) / 2 + 22;
    range(cols).forEach((j) => text(left + j * dx + dx / 2, 52, j, blue, 13));
    range(n).forEach((i) => {
      text(
        left - 32,
        84 + 35 * i,
        id === "chancegame" ? "÷" + 2 ** i : i,
        blue,
      );
      range(cols).forEach((j) => {
        const h = i * cols + j,
          t = a[h],
          hot =
            id === "chancegame"
              ? read("action")[h] === 1
              : id === "stable"
                ? read("mate")[t] === i
                : id === "hungarian"
                  ? read("matched")[j + 1] === i + 1
                  : id === "rankmat"
                    ? read("pivots").includes(j)
                    : j === num("j");
        cell(
          key,
          h,
          left + j * dx + dx / 2,
          84 + 35 * i,
          t,
          dx - 4,
          hot ? orange : t === 0 ? dim : mint,
        );
      });
    });
    height = 80 + 35 * n;
    rows(extra, height + 14);
  } else if (id === "myers") {
    const a = read("a"),
      b = read("b"),
      f = read("front");
    width = Math.max(width, 170 + a.length * 48);
    height = 118 + b.length * 41;
    heading("編集距離 " + show("edits") + "　橙 = 各対角線の最遠到達点");
    a.forEach((v, i) => cell("a", i, 138 + i * 48, 53, v, 35, blue));
    b.forEach((v, i) => cell("b", i, 44, 122 + i * 41, v, 35, blue));
    for (let i = 0; i < a.length; i++)
      for (let j = 0; j < b.length; j++)
        if (a[i] === b[j])
          line(
            { x: 90 + i * 48, y: 81 + j * 41 },
            { x: 138 + i * 48, y: 122 + j * 41 },
            mint,
          );
    for (let i = 1; i < f.length; i += 2)
      if (f[i - 1] <= a.length && f[i] <= b.length)
        text(90 + f[i - 1] * 48, 81 + f[i] * 41, "●", orange, 17);
  } else if (id === "zsearch") {
    heading("接頭辞と一致した長さ Z　−1 は区切り");
    rows(
      [
        ["pattern", "パターン"],
        ["joined", "連結列"],
        ["z", "Z"],
        ["hit", "一致位置"],
      ],
      64,
    );
  } else {
    heading("上位と下位に分けて 3 回の積から合成");
    rows(
      [
        ["parts", "入力"],
        ["terms", "上・下・交差"],
      ],
      65,
    );
    text(320, 189, "上位積 × 基数² + 交差項 × 基数 + 下位積", blue);
    text(320, 229, "積 " + show("product"), mint, 20);
  }
  return { width, height };
}
