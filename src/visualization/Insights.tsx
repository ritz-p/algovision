import type { ReactNode } from "react";
export const insightIds = new Set([
  "tarjan",
  "dominators",
  "blossom",
  "sqrtblocks",
  "mo",
  "kth",
  "distances",
  "probability",
  "expected",
  "runs",
  "lyndon",
  "rotation",
  "determinant",
  "generalcrt",
  "minimax",
  "calipers",
  "halfplanes",
  "inside",
]);
type P = { x: number; y: number };
export type Scene = {
  id: string;
  cols: number;
  children: ReactNode[];
  read: (k: string) => number[];
  num: (k: string, fallback?: number) => number;
  show: (k: string) => string;
  text: (
    x: number,
    y: number,
    label: string | number,
    color?: string,
    size?: number,
  ) => void;
  cell: (
    key: string,
    i: number,
    x: number,
    y: number,
    label: string | number,
    w?: number,
    color?: string,
  ) => void;
  line: (a: P, b: P, color: string, arrow?: boolean, curve?: number) => void;
  row: (
    key: string,
    title: string,
    y: number,
    pick?: number,
    offset?: number,
    n?: number,
  ) => void;
};
const palette = ["#69dfc5", "#89afff", "#f5bf74", "#df98ef", "#fe98a4"];
const [mint, blue, gold] = palette,
  dim = "#536d91";
const range = (n: number) =>
  Array.from({ length: Math.min(1024, Math.max(0, n)) }, (_, i) => i);
export function drawInsight({
  id,
  cols,
  children,
  read,
  num,
  show,
  text,
  cell,
  line,
  row,
}: Scene) {
  let width = 640,
    height = 260;
  const heading = (s: string) => text(width / 2, 20, s, mint, 15);
  const rows = (spec: string[][], y = 66) =>
    spec.forEach(([k, t, p], i) => row(k, t, y + i * 45, num(p || "i")));
  function strip(
    k: string,
    y: number,
    color: (i: number) => string,
    offset = 0,
  ) {
    const a = read(k);
    width = Math.max(width, 50 + a.length * 45);
    a.forEach((_, i) => {
      const j = (i + offset) % a.length;
      cell(
        k,
        j,
        width / 2 + (i - (a.length - 1) / 2) * 45,
        y,
        a[j],
        40,
        color(i),
      );
    });
  }
  if (["tarjan", "dominators", "blossom"].includes(id)) {
    const tar = id === "tarjan",
      dom = id === "dominators",
      n = cols;
    width = Math.max(640, n * 80);
    heading(
      tar
        ? "スタック内は橙、確定後は成分別に着色"
        : dom
          ? "青 = 有向辺　緑 = 直接支配点からの辺"
          : "緑 = マッチング　縮約 " + show("contractions") + " 回",
    );
    const pos = range(n).map((i) => ({
      x: width / 2 + width * 0.34 * Math.sin((i * 2 * Math.PI) / n),
      y: 134 - 80 * Math.cos((i * 2 * Math.PI) / n),
    }));
    read("edges").forEach((w, h) => {
      const u = Math.floor(h / n),
        v = h % n;
      if (!w || !pos[u] || (!tar && !dom && u >= v)) return;
      line(
        pos[u],
        pos[v],
        read("mate")[u] === v ? mint : dim,
        tar || dom,
        tar || dom ? 14 : 0,
      );
    });
    if (dom)
      read("parent").forEach((p, i) => {
        if (pos[p] && pos[i]) line(pos[p], pos[i], mint, true, -21);
      });
    pos.forEach(({ x, y }, i) => {
      const c = read("comp")[i];
      cell(
        "edges",
        i * n,
        x,
        y,
        i,
        38,
        tar && c
          ? palette[(c - 1) % 5]
          : read("active").includes(i) || num("u") === i
            ? gold
            : blue,
      );
    });
    rows(
      tar
        ? [
            ["disc", "発見順", "u"],
            ["low", "low", "u"],
            ["active", "未確定"],
            ["comp", "成分"],
          ]
        : dom
          ? [["parent", "直接支配点", "v"]]
          : read("base").length
            ? [
                ["mate", "相手", "u"],
                ["base", "縮約先", "v"],
                ["queue", "候補"],
              ]
            : [["mate", "相手", "u"]],
      256,
    );
    if (dom) {
      read("dom").forEach((mask, i) => {
        text(68, 300 + i * 28, "頂点 " + i);
        text(
          330,
          300 + i * 28,
          "支配集合  { " +
            range(n)
              .filter((j) => mask & (1 << j))
              .join(", ") +
            " }",
          num("v") === i ? gold : mint,
        );
      });
      height = 310 + 28 * n;
    }
  } else if (["sqrtblocks", "mo", "kth"].includes(id)) {
    const block = id === "sqrtblocks",
      kth = id === "kth",
      l = num("l"),
      r = num("r");
    heading(
      block
        ? "ブロック幅 " +
            show("width") +
            (show("total") === "–" ? "" : "　　部分和 " + show("total"))
        : kth
          ? "値域 [" +
            show("lo") +
            ", " +
            show("hi") +
            ")　残り順位 " +
            show("k")
          : "操作区間 [" + l + ", " + r + ")　異なる値 " + show("kinds"),
    );
    strip("data", 67, (i) =>
      block
        ? palette[Math.floor(i / Math.max(1, num("width"))) % 5]
        : l <= i && i < r
          ? gold
          : blue,
    );
    rows(
      block
        ? [
            ["sums", "ブロック和"],
            ["answers", "区間和"],
          ]
        : kth
          ? [
              ["roots", "版の根"],
              ["counts", "左の個数"],
            ]
          : [
              ["order", "処理順"],
              ["freq", "頻度"],
              ["ans", "解答", "q"],
            ],
      122,
    );
    if (kth)
      text(
        320,
        222,
        num("hi") === num("lo") + 1
          ? "答え  " + show("lo")
          : "左の個数と k を比較",
        gold,
        18,
      );
  } else if (id === "distances" || id === "minimax") {
    const game = id === "minimax",
      key = game ? "score" : "parent",
      a = read(key),
      n = a.length;
    const parent = (i: number) => (game ? Math.floor(i / 2) : a[i]);
    const nodes = range(n).slice(game ? 1 : 0),
      levels: number[][] = [],
      pos: P[] = [];
    const depths: number[] = [];
    for (const i of nodes) {
      const d = (depths[parent(i)] ?? -1) + 1;
      depths[i] = d;
      (levels[d] ??= []).push(i);
    }
    width = Math.max(width, ...levels.map((layer) => layer.length * 73 + 80));
    height = 85 + levels.length * 68;
    heading(
      game
        ? "橙 = 最善手　根の評価 " + (a[1] ?? "–")
        : "節点番号 / 距離和　　橙 = 根の移動先",
    );
    levels.forEach((layer, d) => {
      if (game)
        text(
          36,
          63 + d * 68,
          d === levels.length - 1 ? "葉" : d % 2 ? "MIN" : "MAX",
          blue,
        );
      layer.forEach(
        (u, i) =>
          (pos[u] = {
            x: 61 + ((width - 70) * (i + 0.5)) / layer.length,
            y: 63 + d * 68,
          }),
      );
    });
    for (const u of nodes)
      if (pos[parent(u)])
        line(pos[parent(u)], pos[u], read("path").includes(u) ? gold : dim);
    for (const u of nodes)
      cell(
        key,
        u,
        pos[u].x,
        pos[u].y,
        game ? a[u] : u + " / " + (read("total")[u] ?? "–"),
        58,
        read("path").includes(u) || num("u") === u ? gold : mint,
      );
    if (!game) row("size", "部分木", height - 20);
  } else if (id === "probability" || id === "determinant") {
    const prob = id === "probability",
      key = prob ? "ways" : "a",
      a = read(key);
    heading(
      prob
        ? "成功回数 0 →　　各行の分母で割ると確率"
        : "符号 " + show("sign") + "　　直前のピボット " + show("prev"),
    );
    const n = Math.floor(a.length / cols);
    range(n).forEach((i) =>
      row(
        key,
        prob ? "÷ " + (read("den")[i] ?? "–") : "行 " + i,
        62 + i * 41,
        num(prob ? "j" : "k"),
        i * cols,
        cols,
      ),
    );
    const bottom = 70 + n * 41;
    if (prob)
      text(
        320,
        bottom,
        show("threshold") +
          " 回以上　" +
          show("favorable") +
          " / " +
          (read("den")[n - 1] ?? "–"),
        gold,
        17,
      );
    else {
      row("pivots", "ピボット", bottom);
      text(320, bottom + 45, "行列式　" + show("det"), gold, 18);
    }
    height = bottom + (prob ? 30 : 77);
  } else if (id === "expected") {
    heading("残り距離ごとの期待手数　E[i] = 1 + (E[i−1] + E[i−2]) / 2");
    rows([
      ["num", "分子"],
      ["den", "分母"],
    ]);
    const a = read("num"),
      b = read("den");
    width = Math.max(width, a.length * 60 + 120);
    a.forEach((v, i) => {
      if (!b[i]) return;
      const x = 145 + 60 * i,
        h = (90 * v) / b[i] / Math.max(1, a.length);
      line({ x, y: 249 }, { x, y: 249 - h }, blue);
      text(x, 235 - h, (v / b[i]).toFixed(2), mint, 13);
      text(x, 265, i);
    });
    height = 284;
  } else if (["runs", "lyndon", "rotation"].includes(id)) {
    const n = read("text").length;
    width = Math.max(width, 50 + n * 45);
    const x = (i: number) => width / 2 + (i - (n - 1) / 2) * 45;
    const cuts = read("cuts");
    const rot = id === "rotation";
    heading(
      rot
        ? "開始候補 i = " +
            show("i") +
            "　j = " +
            show("j") +
            "　共通長 " +
            show("k")
        : id === "runs"
          ? "極大周期区間　p = 最小周期"
          : "同じ色が一つの Lyndon 語",
    );
    strip("text", 65, (i) =>
      rot && [num("i"), num("j")].includes(i)
        ? gold
        : cuts.length
          ? palette[cuts.filter((c) => c <= i).length % 5]
          : blue,
    );
    range(n).forEach((i) => text(x(i), 99, i));
    if (id === "runs") {
      read("periods").forEach((p, i) => {
        const l = read("start")[i],
          r = read("end")[i],
          y = 140 + i * 38;
        line({ x: x(l) - 15, y }, { x: x(r - 1) + 15, y }, palette[i % 5]);
        text((x(l) + x(r - 1)) / 2, y - 14, "p = " + p, palette[i % 5]);
        height = Math.max(height, y + 25);
      });
    } else if (rot) {
      const off = num("best", num("i", 0));
      text(width / 2, 141, "回転の開始 " + off, gold);
      strip("text", 183, (i) => (i < num("k") ? gold : mint), off);
    } else row("cuts", "分割位置", 158);
  } else if (id === "generalcrt") {
    heading(variableStatus());
    function variableStatus() {
      return show("ok") === "false"
        ? "余りが両立しないため解なし"
        : "x ≡ " +
            show("x") +
            "　(mod " +
            show("period") +
            ")" +
            (show("a") === "–" ? "" : "　　最大公約数 " + show("a"));
    }
    rows([
      ["mods", "法"],
      ["rem", "余り"],
      ["values", "統合した解"],
      ["periods", "周期"],
    ]);
  } else {
    const half = id === "halfplanes",
      inside = id === "inside";
    const coords = (k: string) =>
      range(Math.floor(read(k).length / 2)).map((i) => ({
        x: read(k)[i * 2],
        y: read(k)[i * 2 + 1],
      }));
    const poly = half
      ? read("ds").map((d, i) => ({
          x: read("xs")[i] / d,
          y: read("ys")[i] / d,
        }))
      : coords("points");
    const q = coords("queries"),
      all = [...poly, ...q],
      xs = all.map((p) => p.x),
      ys = all.map((p) => p.y);
    const l = Math.min(0, ...xs),
      r = Math.max(1, ...xs),
      b = Math.min(0, ...ys),
      t = Math.max(1, ...ys);
    const scale = Math.min(510 / (r - l), 196 / (t - b));
    const project = ({ x, y }: P) => ({
      x: 320 + (x - (l + r) / 2) * scale,
      y: 155 - (y - (b + t) / 2) * scale,
    });
    if (half && poly.length) {
      const mid = (a: number[]) => a.reduce((s, v) => s + v, 0) / a.length,
        mx = mid(xs),
        my = mid(ys);
      poly.sort(
        (a, b) =>
          Math.atan2(a.y - my, a.x - mx) - Math.atan2(b.y - my, b.x - mx),
      );
    }
    heading(
      half
        ? "全ての半平面に含まれる領域　" + poly.length + " 頂点"
        : inside
          ? "緑 = 内　赤 = 外　橙 = 境界"
          : "直径の二乗 " + show("best") + "　　橙 = 最長の対",
    );
    const pts = poly.map(project);
    children.push(
      <polygon
        key={children.length}
        points={pts.map((p) => p.x + "," + p.y).join(" ")}
        stroke={blue}
        strokeWidth="2"
        fill="#27436c"
        fillOpacity=".45"
      />,
    );
    const dot = (p: P, c: string, label: string) => {
      children.push(
        <circle key={children.length} cx={p.x} cy={p.y} r={5} fill={c} />,
      );
      text(p.x + 12, p.y - 10, label, c, 13);
    };
    if (pts[num("i")] && pts[num("j")])
      line(pts[num("i")], pts[num("j")], mint);
    if (!half && pts[num("a")] && pts[num("b")])
      line(pts[num("a")], pts[num("b")], gold);
    pts.forEach((p, i) =>
      dot(
        p,
        blue,
        half
          ? "(" + poly[i].x.toFixed(1) + "," + poly[i].y.toFixed(1) + ")"
          : String(i),
      ),
    );
    q.forEach((p, i) =>
      dot(
        project(p),
        [palette[4], mint, gold][read("answer")[i]] ?? dim,
        "Q" + i,
      ),
    );
    if (inside) row("answer", "判定", 307, num("q"));
    height = inside ? 340 : 289;
  }
  return { width, height };
}
