import { Details } from "./Details";
import { Lessons, lessonIds } from "./Lessons";
import { Study, studyIds } from "./Study";
import type { ReactNode } from "react";
import type { Props } from "./Advanced";
import { highlights } from "./model";
import { useSession } from "../store";

const mint = "#63e3be",
  gold = "#ffcc6a",
  blue = "#82adff",
  dim = "#9aafcc",
  pink = "#ff9295",
  ink = "#111622",
  white = "#edf3ff";
const indices = (n: number) =>
  Array.from({ length: Math.max(0, Math.min(n, 1024)) }, (_, i) => i);
export function Atlas({ vars, fields: f, event, v }: Props) {
  const id = f.atlas;
  if (lessonIds.has(id)) return <Lessons {...{ vars, event, fields: f, v }} />;
  if (studyIds.has(id))
    return <Study fields={f} vars={vars} event={event} v={v} key={id} />;
  const get = (k: string) => vars.findLast((w) => w.name === f[k]);
  const arr = (k: string) => {
    const x = get(k)?.value;
    return Array.isArray(x) ? x : [];
  };
  const num = (k: string, fallback = -1) => {
    const x = get(k)?.value;
    return typeof x === "number" ? x : fallback;
  };
  const hot = (key: string, i: number) => highlights(event, f[key]).includes(i);
  const inspect = (key: string, i: number) => {
    const a = get(key);
    if (a)
      useSession.getState().inspectHistory({
        name: a.name,
        scope: a.scope,
        index: i,
        showReads: true,
      });
  };
  const shapes: ReactNode[] = [];
  let w = 620,
    h = 272;
  const txt = (
    x: number,
    y: number,
    s: string | number,
    c = white,
    size = 14,
    align: "middle" | "start" = "middle",
  ) =>
    shapes.push(
      <text
        key={shapes.length}
        x={x}
        y={y}
        fill={c}
        textAnchor={align}
        dominantBaseline="central"
        fontSize={size}
      >
        {s}
      </text>,
    );
  const line = (
    x: number,
    y: number,
    u: number,
    b: number,
    c = dim,
    weight = 1.6,
  ) =>
    shapes.push(
      <line
        key={shapes.length}
        x1={x}
        x2={u}
        y1={y}
        y2={b}
        stroke={c}
        strokeWidth={weight}
      />,
    );
  function cell(
    x: number,
    y: number,
    width: number,
    height: number,
    s: string | number,
    c = blue,
    key = "",
    index = 0,
    fill = "#1b2a43",
  ) {
    const active = key !== "pos" && hot(key, index);
    const color = active ? gold : c;
    shapes.push(
      <g
        key={shapes.length}
        style={{ cursor: key ? "pointer" : undefined }}
        onClick={() => inspect(key, index)}
      >
        <rect
          x={x - width / 2}
          y={y - height / 2}
          width={width}
          height={height}
          rx={Math.min(height / 2, 7)}
          stroke={color}
          strokeWidth={active ? 2 : 1}
          fill={active ? "#513d23" : fill}
        />
        <text
          x={x}
          y={y}
          textAnchor="middle"
          dominantBaseline="central"
          fontSize={Math.min(
            16,
            ((width - 4) / Math.max(1, String(s).length)) * 1.5,
          )}
          fill={active ? gold : white}
        >
          {s}
        </text>
      </g>,
    );
  }
  function strip(
    key: string,
    label: string,
    y: number,
    values = arr(key),
    selected = -1,
  ) {
    const dx = Math.min(52, Math.max(26, 500 / Math.max(values.length, 1)));
    w = Math.max(w, 120 + dx * values.length);
    txt(14, y, label, dim, 13, "start");
    values.forEach((x, i) =>
      cell(
        108 + dx * (i + 0.5),
        y,
        dx - 4,
        30,
        x,
        selected === i ? gold : blue,
        key,
        i,
        selected === i ? "#514022" : undefined,
      ),
    );
  }
  const n = v.cols ?? v.value.length;
  const show = (role: string) =>
    num(role) === -1 && !get(role) ? "–" : String(num(role));
  function table(
    key: string,
    x: number,
    y: number,
    cols: number,
    active: (r: number, c: number) => boolean,
    rows = 1024,
  ) {
    const data = arr(key);
    if (cols < 1) return;
    const width = Math.min(62, Math.max(34, (w - x - 20) / cols));
    data.slice(0, cols * rows).forEach((val, k) => {
      const i = Math.floor(k / cols),
        j = k % cols;
      const on = active(i, j);
      cell(
        x + (j + 0.5) * width,
        y + i * 36,
        width - 4,
        32,
        val === 999 && id === "johnson" ? "∞" : val,
        on ? mint : blue,
        key,
        k,
        on ? "#15504c" : undefined,
      );
    });
    w = Math.max(w, x + cols * width + 12);
    h = Math.max(h, y + Math.min(rows, Math.ceil(data.length / cols)) * 36);
  }
  if (id === "johnson") {
    strip("h", "補正 h", 30);
    txt(
      310,
      72,
      "始点 " +
        show("start") +
        "　 辺 " +
        show("u") +
        " → " +
        show("v") +
        "　 補正後の重み " +
        show("weight"),
      mint,
    );
    txt(76, 73, "↓", dim);
    table("dist", 110, 111, n, (i, j) => i === num("start") || j === num("v"));
    indices(n).forEach((i) => txt(76, 111 + i * 36, i, dim));
    strip("done", "確定", h + 5);
    h += 32;
  } else if (id === "hopcroft") {
    const count = Math.min(32, Math.max(1, num("n", 4)));
    h = Math.max(h, count * 48 + 110);
    txt(
      310,
      22,
      "増加路の長さ " +
        (num("limit") === 999 ? "∞" : show("limit")) +
        "　　組数 " +
        show("count"),
      mint,
    );
    indices(count).forEach((i) =>
      indices(count).forEach((j) => {
        if (arr("edge")[i * count + j]) {
          const matched = arr("left")[i] === j;
          line(
            174,
            60 + i * 48,
            446,
            60 + j * 48,
            hot("edge", i * count + j) ? gold : matched ? mint : "#425879",
            matched ? 4 : 1.5,
          );
        }
      }),
    );
    indices(count).forEach((i) => {
      cell(150, 60 + i * 48, 48, 34, "L" + i, blue, "left", i);
      cell(470, 60 + i * 48, 48, 34, "R" + i, blue, "right", i);
      const l = arr("level")[i];
      if (l !== undefined)
        txt(84, 60 + i * 48, "層 " + (l === 999 ? "∞" : l), dim);
    });
    strip("q", "探索待ち", h - 27);
  } else if (id === "persistent") {
    strip("roots", "版ごとの根", 27);
    const roots = arr("roots"),
      sum = arr("sum");
    w = Math.max(w, 65 * sum.length + 50);
    h = 318;
    const xy = (i: number) => [
      40 + i * 65,
      i === 0 ? 265 : 90 + ((i - 1) % 3) * 88,
    ];
    for (const role of ["left", "right"])
      arr(role).forEach((child, i) => {
        if (child > 0 && child < sum.length) {
          const [x, y] = xy(i),
            [u, b] = xy(child);
          line(x, y, u, b, role === "left" ? blue : mint, 2.5);
        }
      });
    sum.forEach((a, i) => {
      const [x, y] = xy(i);
      cell(x, y, 46, 30, a, roots.includes(i) ? gold : blue, "sum", i);
      txt(x, y - 24, "#" + i, dim, 12);
    });
    txt(
      w / 2,
      301,
      "節点の和　　青は左の子、緑は右の子　　#0 は未更新区間",
      dim,
    );
  } else if (id === "sparse") {
    strip("data", "元の列", 27);
    txt(
      310,
      68,
      "[" + show("lo") + ", " + show("hi") + ")　　最小値 " + show("best"),
      mint,
    );
    table(
      "table",
      100,
      108,
      n,
      (i, j) => i === num("row") && (j === num("lo") || j === num("other")),
    );
    arr("widths").forEach((v, i) => txt(54, 108 + 36 * i, "幅 " + v, dim));
  } else if (id === "skiplist") {
    const keys = arr("key"),
      order = indices(keys.length)
        .slice(1)
        .sort((a, b) => keys[a] - keys[b]);
    order.unshift(0);
    w = Math.max(w, keys.length * 66 + 90);
    for (const k of [2, 1, 0]) {
      const y = 52 + (2 - k) * 59;
      txt(34, y, "L" + k, dim);
      let i = 0;
      const seen = new Set<number>();
      while (!seen.has(i) && keys[i] !== undefined) {
        seen.add(i);
        const next = arr("next")[k * n + i],
          x = 89 + order.indexOf(i) * 66;
        if (next > 0) line(x, y, 89 + order.indexOf(next) * 66, y, mint, 2);
        cell(
          x,
          y,
          42,
          32,
          i === 0 ? "先頭" : keys[i],
          i === num("p") ? gold : blue,
          "next",
          k * n + i,
        );
        if (!next) break;
        i = next;
      }
    }
    strip("path", "探索 → " + show("target"), 231);
  } else if (id === "boyer") {
    const start = num("start", 0),
      j = num("j");
    w = Math.max(w, 115 + n * 41);
    for (const role of ["text", "pat"]) {
      const row = role === "text";
      txt(48, row ? 65 : 110, row ? "本文" : "検索語", dim);
      arr(role).forEach((a, i) => {
        const col = i + (row ? 0 : start);
        if (col >= n) return;
        cell(
          100 + col * 41,
          row ? 65 : 110,
          37,
          31,
          String.fromCharCode(97 + a),
          col === start + j ? gold : blue,
          role,
          i,
        );
        if (row) txt(100 + col * 41, 30, i, dim, 12);
      });
    }
    txt(310, 156, "照合開始 " + start + "　　移動幅 " + show("shift"), mint);
    strip("last", "最終位置", 198);
    strip("hits", "一致", 240);
  } else if (id === "automaton") {
    strip("text", "文字列", 24, arr("text"), num("i"));
    txt(
      310,
      64,
      "状態　　 長さ　　接尾辞リンク　　 遷移先  a   /   b   /   c",
      dim,
    );
    const size = Math.min(arr("len").length, num("size", 1));
    indices(size).forEach((i) => {
      const y = 99 + i * 36;
      cell(112, y, 45, 29, i, i === num("cur") ? gold : blue);
      cell(191, y, 52, 29, arr("len")[i], blue, "len", i);
      cell(288, y, 80, 29, "→ " + (arr("link")[i] ?? "–"), mint, "link", i);
    });
    table("go", 367, 99, 3, (i, j) => i === num("p") && j === num("c"), size);
    txt(
      w / 2,
      h + 2,
      "異なる部分文字列 " + show("distinct") + "　　−1 は遷移なし",
      mint,
    );
    h += 25;
  } else if (id === "edit_distance") {
    txt(
      310,
      24,
      "行 " +
        show("i") +
        "　列 " +
        show("j") +
        "　　0 一致 ・ 1 置換 ・ 2 削除 ・ 3 挿入",
      dim,
    );
    table("dp", 108, 64, n, (i, j) => i === num("i") && j === num("j"));
    strip("path", "復元（逆順）", h + 9);
    h += 34;
  } else if (id === "matrix_power") {
    txt(
      310,
      46,
      "残りの指数　" +
        show("exp") +
        "　　　" +
        (num("exp") % 2 === 1 ? "積に含める" : "下位ビット 0"),
      mint,
      17,
    );
    txt(176, 94, "累積した積", dim);
    txt(440, 94, "現在の底", dim);
    table("result", 114, 137, 2, () => false);
    table("base", 378, 137, 2, () => false);
    txt(310, 156, "×", gold, 26);
  } else if (id === "crt") {
    strip("mods", "法", 40, arr("mods"), num("i"));
    strip("rem", "余り", 88, arr("rem"), num("i"));
    strip("answers", "統合した解", 136);
    txt(310, 191, "加える周期の個数 k = " + show("k"), dim);
    txt(
      310,
      231,
      "x ≡ " + show("x") + "  (mod " + show("period") + ")",
      mint,
      22,
    );
  } else if (id === "gauss") {
    txt(
      310,
      32,
      "ピボット行 " +
        show("pivot") +
        "　　消去係数 " +
        show("factor") +
        "　　右辺 " +
        show("rhs"),
      dim,
    );
    table("a", 160, 79, n, (i, j) => i === num("row") || j === num("k"));
    h += 32;
    strip("solution", "解", h - 27, arr("solution"), num("row"));
  } else if (["cuts", "euler", "zero_one", "bidir"].includes(id)) {
    w = Math.max(620, 86 * n);
    const point = indices(n).map((i) => ({
      x: w / 2 + Math.cos((2 * Math.PI * i) / n - Math.PI) * w * 0.38,
      y: 106 + Math.sin((2 * Math.PI * i) / n - Math.PI) * 73,
    }));
    const bridge = arr("bridges"),
      rest = arr("rest"),
      dist = arr("dist");
    for (let i = 0; i < n; i++)
      for (let j = i + 1; j < n; j++) {
        const k = i * n + j,
          value = v.value[k];
        if (value === undefined || value < (id === "zero_one" ? 0 : 1))
          continue;
        const marked = bridge.some(
          (a, t) =>
            t % 2 === 0 &&
            ((a === i && bridge[t + 1] === j) ||
              (a === j && bridge[t + 1] === i)),
        );
        const current =
          hot("edge", k) ||
          hot("edge", j * n + i) ||
          hot("rest", k) ||
          hot("rest", j * n + i);
        const c = current
          ? gold
          : marked
            ? pink
            : rest[k] === 0
              ? "#374258"
              : mint;
        const a = point[i],
          b = point[j];
        line(a.x, a.y, b.x, b.y, c, marked || current ? 4 : 2);
        if (id === "zero_one")
          cell((a.x + b.x) / 2, (a.y + b.y) / 2, 23, 21, value, c, "edge", k);
      }
    point.forEach(({ x, y }, i) => {
      const c = arr("cut")[i] ? pink : num("u") === i ? gold : blue;
      cell(x, y, 39, 34, i, c, "edge", i * n, arr("cut")[i] ? "#742e45" : ink);
      if (id === "bidir")
        txt(
          x,
          y + 26,
          (arr("front")[i] ?? "-") + " / " + (arr("back")[i] ?? "-"),
          num("meet") === i ? gold : mint,
          13,
        );
      if (id === "cuts")
        txt(
          x,
          y + 27,
          (arr("order")[i] ?? "-") + " / " + (arr("low")[i] ?? "-"),
          dim,
          12,
        );
      if (id === "zero_one")
        txt(x, y + 27, "d = " + (dist[i] >= 0 ? dist[i] : "∞"), mint, 13);
    });
    if (id === "cuts")
      txt(w / 2, 249, "発見順 / low　　赤い辺は橋、赤い頂点は関節点", pink);
    if (id === "bidir")
      txt(
        w / 2,
        246,
        "始点から / 終点から　　合流 " +
          show("meet") +
          "　　距離 " +
          (num("best") === 999 ? "未確定" : show("best")),
        mint,
      );
    if (id === "euler") {
      strip("stack", "探索中", 233);
      strip("path", "復帰順", 272);
      h = 298;
    }
    if (id === "zero_one") strip("queue", "両端キュー", 246);
  } else if (["treedp", "hld", "btree", "treap"].includes(id)) {
    const root = num("root", 0),
      bt = id === "btree",
      treap = id === "treap",
      counts = arr("count"),
      child = arr("child");
    const children = (i: number) =>
      bt
        ? child.slice(4 * i, 4 * i + (counts[i] ?? 0) + 1)
        : treap
          ? [arr("left")[i], arr("right")[i]]
          : indices(n).filter((j) => j !== i && v.value[j] === i);
    const nodes = [{ id: root, p: -1, d: 0 }],
      seen = new Set([root]);
    for (const node of nodes)
      for (const j of children(node.id)) {
        if (j >= 0 && j < (bt ? counts.length : n) && !seen.has(j)) {
          nodes.push({ id: j, p: node.id, d: node.d + 1 });
          seen.add(j);
        }
      }
    const depth = nodes.at(-1)!.d;
    const layers = indices(depth + 1).map((d) =>
      nodes.filter((a) => a.d === d),
    );
    w = Math.max(w, ...layers.map((row) => row.length * (bt ? 135 : 85)));
    h = Math.max(h, 88 + depth * 64);
    const xy = new Map<number, { x: number; y: number }>();
    layers.forEach((row, d) =>
      row.forEach((a, j) =>
        xy.set(a.id, {
          x: ((j + 0.5) * w) / row.length,
          y: 29 + (d * (h - 106)) / Math.max(depth, 1),
        }),
      ),
    );
    nodes.forEach(({ id: i, p }) => {
      const a = xy.get(i)!,
        b = xy.get(p);
      const heavy = arr("heavy")[p] === i;
      if (b)
        line(a.x, a.y, b.x, b.y, heavy ? mint : "#546885", heavy ? 5 : 1.6);
    });
    nodes.forEach(({ id: i }) => {
      const { x, y } = xy.get(i)!;
      const chosen = arr("chosen")[i],
        color =
          i === num("u") || (treap && i === num("i"))
            ? gold
            : chosen
              ? mint
              : blue;
      if (bt) {
        const len = counts[i] ?? 0;
        if (!len) cell(x, y, 42, 32, "∅", color);
        for (let j = 0; j < len; j++)
          cell(
            x + (j - (len - 1) / 2) * 40,
            y,
            38,
            33,
            v.value[3 * i + j],
            color,
            "keys",
            3 * i + j,
          );
      } else {
        cell(
          x,
          y,
          42,
          32,
          treap ? v.value[i] : i,
          color,
          treap ? "key" : "parent",
          i,
          chosen ? "#14604c" : ink,
        );
        const note = treap
          ? "p " + (arr("priority")[i] ?? "–")
          : id === "hld"
            ? "先頭 " +
              (i === 0
                ? 0
                : get("head")?.cells?.[i]?.step ===
                    get("head")?.cells?.[0]?.step
                  ? "–"
                  : (arr("head")[i] ?? "–"))
            : (arr("take")[i] ?? "–") + " / " + (arr("skip")[i] ?? "–");
        cell(x, y + 26, 62, 18, note, dim);
      }
    });
    txt(
      w / 2,
      h - 17,
      bt
        ? "挿入キー " +
            (num("x") < 0 ? "—" : num("x")) +
            "　　各ノードは最大 3 キー"
        : treap
          ? "上段はキー、p は優先度　　根 " + v.value[root]
          : id === "hld"
            ? "緑の太線は重い辺　　同じ先頭の頂点が 1 本のパス"
            : "採用 / 見送り　　復元した集合 { " +
              arr("path").join(", ") +
              " }",
      mint,
    );
  } else if (id === "queens" || id === "sudoku") {
    const queen = id === "queens",
      size = queen ? v.value.length : 9,
      d = Math.max(28, Math.floor(255 / size));
    h = size * d + 20;
    w = Math.max(w, size * d + 205);
    for (let r = 0; r < size; r++)
      for (let c = 0; c < size; c++) {
        const i = r * size + c,
          mark = queen ? v.value[r] === c : arr("puzzle")[i] > 0;
        const trial =
          r === num(queen ? "row" : "r") && c === num(queen ? "col" : "c");
        const fill = queen
          ? (r + c) % 2
          : (Math.floor(r / 3) + Math.floor(c / 3)) % 2;
        cell(
          60 + (c + 0.5) * d,
          10 + (r + 0.5) * d,
          d - 1,
          d - 1,
          queen ? (mark ? "♛" : "") : v.value[i] || "",
          trial ? gold : mark ? mint : "#3a4b63",
          queen ? "pos" : "board",
          queen ? r : i,
          trial ? "#62421e" : mark ? "#15594f" : fill ? "#23334d" : ink,
        );
      }
    const x = w - 123;
    txt(x, 72, queen ? "クイーン配置数" : "空きマス", dim);
    txt(
      x,
      112,
      queen
        ? v.value.filter((a) => a >= 0).length + " / " + size
        : v.value.filter((a) => !a).length,
      mint,
      27,
    );
    txt(x, 169, queen ? "試行する列" : "試行する数字", dim);
    txt(
      x,
      204,
      num(queen ? "col" : "x") < 0 ? "—" : num(queen ? "col" : "x"),
      gold,
      22,
    );
  } else if (id === "interval" || id === "digits") {
    const digit = id === "digits",
      cols = v.cols ?? 1,
      rows = v.value.length / cols;
    w = Math.max(w, 100 + cols * 106);
    h = Math.max(272, 104 + rows * 36);
    for (const [b, k] of (digit ? ["dp", "best"] : ["dp", "split"]).entries()) {
      const x = w * (0.25 + 0.5 * b);
      txt(
        x,
        19,
        b === 0
          ? digit
            ? "該当する個数"
            : "最小乗算回数"
          : digit
            ? "最大の候補"
            : "分割位置 k",
        mint,
      );
      if (digit) txt(x, 40, "上限と同じ　　小さい", dim, 12);
      arr(k).forEach((a, i) => {
        const row = Math.floor(i / cols),
          col = i % cols;
        if (!digit && row > col) return;
        cell(
          x + (col - (cols - 1) / 2) * (digit ? 86 : 48),
          64 + row * 36,
          digit ? 82 : 45,
          32,
          a < 0 ? "—" : a,
          hot(k, i) ? gold : blue,
          k,
          i,
        );
      });
    }
    txt(
      w / 2,
      h - 19,
      (digit ? "最大の例　" : "復元した分割順　") +
        (arr("path").join(digit ? "" : " → ") || "計算中"),
      gold,
    );
  } else if (id === "sieve") {
    const cols = Math.ceil(Math.sqrt(n));
    w = Math.max(w, cols * 44 + 20);
    h = Math.max(272, 55 + Math.ceil(n / cols) * 32);
    v.value.forEach((x, i) =>
      cell(
        w / 2 + ((i % cols) - (cols - 1) / 2) * 44,
        22 + Math.floor(i / cols) * 32,
        40,
        28,
        i,
        x ? mint : "#364154",
        "prime",
        i,
        x ? "#13483f" : "#191f2d",
      ),
    );
    txt(w / 2, h - 20, "緑は素数候補　　基準 p = " + num("p", 2), mint);
  } else if (id === "gcd" || id === "power" || id === "subset") {
    if (id === "gcd") {
      strip("remainders", "余りの列", 68);
      txt(
        w / 2,
        153,
        num("b") === 0
          ? "最大公約数　" + num("a")
          : num("a") + " mod " + num("b") + " = " + (num("a") % num("b")),
        mint,
        26,
      );
      txt(w / 2, 208, "余りが 0 になるまで、除数と余りを次の組にする", dim);
    } else if (id === "power") {
      strip("powers", "二乗の列", 62);
      strip("bits", "下位ビット", 113);
      txt(
        w / 2,
        173,
        "残りの指数　" + num("exp") + "　　　累積値　" + num("result", 1),
        mint,
        21,
      );
      txt(w / 2, 221, "ビットが 1 の位置だけを積に含める", dim);
    } else {
      const dx = Math.max(26, Math.min(92, 520 / n));
      w = Math.max(w, dx * n + 20);
      arr("values").forEach((x, i) => {
        const choice = v.value[i];
        const col = w / 2 + (i - (n - 1) / 2) * dx;
        cell(
          col,
          79,
          dx - 6,
          60,
          x,
          choice === 1 ? mint : blue,
          "choice",
          i,
          choice === 1 ? "#175749" : ink,
        );
        txt(
          col,
          130,
          choice === 1 ? "採用" : choice === 0 ? "除外" : "未決定",
          choice === 1 ? mint : dim,
          13,
        );
      });
      txt(
        w / 2,
        210,
        "合計 " + num("sum", 0) + "　/　目標 " + num("goal"),
        gold,
        22,
      );
    }
  } else if (id === "fft") {
    strip("signal", "入力", 26);
    strip("real", "実部 ×10⁴", 174);
    strip("imag", "虚部 ×10⁴", 218);
    const width = num("width", 0);
    for (let j = 0; j < 8; j++) {
      const x = 134 + j * 52;
      if (width > 1 && width <= 8) {
        const t = j ^ (width / 2);
        line(
          x,
          47,
          134 + t * 52,
          145,
          num("u") === j || num("v") === j ? gold : "#465b80",
          2,
        );
      }
      line(x, 47, x, 145, blue);
    }
    txt(
      w / 2,
      252,
      width > 8
        ? "周波数成分が確定"
        : width > 0
          ? "バタフライ演算　幅 " + width
          : "ビット反転順に並べ替え",
      mint,
    );
  } else {
    const max = Math.max(1, ...v.value.map(Math.abs)),
      dx = Math.max(24, Math.min(68, 560 / n));
    w = Math.max(w, dx * n + 20);
    v.value.forEach((a, i) => {
      const x = w / 2 + (i - (n - 1) / 2) * dx;
      const y = (112 * Math.abs(a)) / max;
      const selected =
        id === "shell" && (i === num("j") || i === num("j") - num("gap"));
      const color = hot("data", i) ? gold : selected ? mint : blue;
      shapes.push(
        <rect
          key={shapes.length}
          x={x - dx * 0.34}
          y={145 - y}
          height={y + 1}
          width={dx * 0.68}
          rx="4"
          fill={color}
          onClick={() => inspect("data", i)}
        />,
      );
      txt(x, 130 - y, a, color);
      txt(x, 160, i, dim, 12);
    });
    if (id === "shell")
      txt(w / 2, 221, "比較間隔　" + num("gap", Math.floor(n / 2)), mint, 22);
    else {
      strip(
        "count",
        id === "radix" ? "桁の累計" : "残りの度数",
        201,
        arr("count"),
        num(id === "radix" ? "d" : "x"),
      );
      if (id === "radix") strip("output", num("place", 1) + " の位", 246);
      else txt(w / 2, 248, "次の書き込み位置　" + num("pos", 0), mint);
    }
  }
  return (
    <>
      <Details id={id} arr={arr} num={num} />
      <div className="plot atlas" style={{ display: "flex" }}>
        <svg
          aria-label={id}
          viewBox={"0 0 " + w + " " + h}
          style={{
            width: "100%",
            height: "100%",
            minWidth: w > 760 ? w : 0,
            minHeight: h > 430 ? h : 0,
          }}
        >
          {shapes}
        </svg>
      </div>
    </>
  );
}
