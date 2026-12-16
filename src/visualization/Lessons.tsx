import { drawMore, moreIds } from "./More";
import { drawInsight, insightIds } from "./Insights";
import { useId, type ReactNode } from "react";
import { useSession } from "../store";
import { highlights } from "./model";
import type { Props } from "./Advanced";
export const lessonIds = new Set([
  "independent",
  "mst_edges",
  "mincut",
  "beats",
  "lichao",
  "xortrie",
  "bwt",
  "fmindex",
  "sais",
  "jordan",
  "dlog",
  "primitive",
  ...moreIds,
  ...insightIds,
  "condense",
  "twosat",
  "lcp",
  "jumpdp",
  "sos",
  "cht",
  "divide_dp",
  "egcd",
  "miller",
  "rho",
  "ntt",
  "linkcut",
]);
const colors = [
  "#6bdcca",
  "#82adff",
  "#f9bc73",
  "#e295f2",
  "#eb8b9e",
  "#91d5ff",
];
const [mint, blue, gold] = colors,
  dim = "#9aaecb";
const range = (n: number) =>
  Array.from({ length: Math.max(0, Math.min(1024, n)) }, (_, i) => i);
type Point = { x: number; y: number };
export function Lessons({
  vars,
  event,
  fields: f,
  v,
}: Pick<Props, "vars" | "event" | "fields" | "v">) {
  const id = f.atlas,
    marker = useId();
  const variable = (k: string) => vars.findLast((u) => u.name === f[k]);
  const read = (k: string) => {
    const a = variable(k)?.value;
    return Array.isArray(a) ? a : [];
  };
  const num = (k: string, fallback = -1) => {
    const a = variable(k)?.value;
    return typeof a === "number" ? a : fallback;
  };
  const show = (k: string) => String(variable(k)?.value ?? "–");
  const children: ReactNode[] = [];
  let width = 640,
    height = 264;
  function text(
    x: number,
    y: number,
    label: string | number,
    c = dim,
    size = 14,
  ) {
    children.push(
      <text
        key={children.length}
        x={x}
        y={y}
        fill={c}
        textAnchor="middle"
        dominantBaseline="central"
        fontSize={size}
      >
        {label}
      </text>,
    );
  }
  function line(a: Point, b: Point, color: string, arrow = false, curve = 0) {
    const dx = b.x - a.x,
      dy = b.y - a.y,
      r = Math.hypot(dx, dy) || 1,
      margin = arrow ? 22 : 0;
    children.push(
      <path
        key={children.length}
        stroke={color}
        strokeWidth={2}
        fill="none"
        markerEnd={arrow ? "url(#" + marker + ")" : undefined}
        d={`M${a.x},${a.y} Q${(a.x + b.x) / 2 - (curve * dy) / r},${(a.y + b.y) / 2 + (curve * dx) / r} ${b.x - (dx / r) * margin},${b.y - (dy / r) * margin}`}
      />,
    );
  }
  function cell(
    k: string,
    i: number,
    x: number,
    y: number,
    label: string | number,
    w = 48,
    c = blue,
  ) {
    const z = variable(k);
    const on = z && highlights(event, z.name).includes(i);
    children.push(
      <g
        key={children.length}
        style={{ cursor: "pointer" }}
        onClick={() =>
          z &&
          useSession.getState().inspectHistory({
            name: z.name,
            scope: z.scope,
            index: i,
            showReads: true,
          })
        }
      >
        <rect
          x={x - w / 2}
          y={y - 15}
          width={w}
          height={30}
          rx={6}
          stroke={on ? gold : c}
          fill={on ? "#594220" : "#182337"}
        />
        <text
          x={x}
          y={y}
          textAnchor="middle"
          dominantBaseline="central"
          fill={on ? gold : c}
          fontSize={Math.min(
            15,
            (1.44 * w) / Math.max(1, String(label).length),
          )}
        >
          {label}
        </text>
      </g>,
    );
  }
  function row(
    k: string,
    title: string,
    y: number,
    pick = -1,
    offset = 0,
    n = read(k).length,
  ) {
    const values = read(k).slice(offset, offset + n);
    const dx = Math.max(49, Math.min(64, 510 / Math.max(1, values.length)));
    width = Math.max(width, 130 + dx * values.length);
    height = Math.max(height, y + 32);
    text(59, y, title);
    values.forEach((a, i) =>
      cell(
        k,
        i + offset,
        119 + dx * (i + 0.5),
        y,
        a === 999999 ? "∞" : a,
        dx - 5,
        i === pick ? gold : mint,
      ),
    );
  }
  if (insightIds.has(id) || moreIds.has(id)) {
    const frame = (moreIds.has(id) ? drawMore : drawInsight)({
      id,
      read,
      num,
      show,
      line,
      text,
      cell,
      row,
      cols: v.cols ?? 1,
      children,
    });
    width = Math.max(width, frame.width);
    height = Math.max(height, frame.height);
  } else if (id === "independent" || id === "mincut") {
    const cut = id === "mincut",
      k = cut ? "cap" : "edges",
      a = read(k),
      n = v.cols ?? 1,
      mask = num("mask", num("answer", 0));
    width = Math.max(width, n * 84);
    height = Math.max(294, n * 46 + 60);
    const chosen = (i: number) =>
      cut ? read("side")[i] === 1 : !!((mask >> i) & 1);
    const pts = range(n).map((i) => ({
      x: width / 2 + (width / 2 - 100) * Math.sin((2 * Math.PI * i) / n),
      y: height / 2 + 4 - (height / 2 - 56) * Math.cos((2 * Math.PI * i) / n),
    }));
    text(
      width / 2,
      16,
      cut
        ? "緑 = 始点側　橙 = 外向きのカット辺"
        : "緑 = 選択中　赤 = 同時に選べない辺",
      mint,
    );
    a.forEach((w, j) => {
      const u = Math.floor(j / n),
        b = j % n;
      if (!w || !pts[u] || (!cut && u >= b)) return;
      const p = pts[u],
        q = pts[b],
        color =
          chosen(u) && (cut ? !chosen(b) : chosen(b))
            ? cut
              ? gold
              : colors[4]
            : "#526987";
      line(p, q, color, cut);
      if (cut)
        cell(
          k,
          j,
          (p.x + q.x) / 2,
          (p.y + q.y) / 2,
          w,
          30,
          color === gold ? gold : dim,
        );
    });
    pts.forEach((p, i) =>
      cell(k, i * n, p.x, p.y, i, 40, chosen(i) ? mint : blue),
    );
    text(
      width / 2,
      height - 17,
      cut
        ? "最大流 " + show("flow") + "　カット容量 " + show("cut")
        : "最大 " +
            show("best") +
            "　頂点 { " +
            range(n)
              .filter((i) => (num("answer", 0) >> i) & 1)
              .join(", ") +
            " }",
      gold,
      16,
    );
  } else if (id === "mst_edges") {
    text(
      320,
      23,
      "最小費用 " + show("best") + "　最小全域木 " + show("trees") + " 本",
      mint,
      16,
    );
    const edges = read("edges"),
      trees = num("trees", 0);
    height = 85 + (edges.length / 3) * 40;
    ["選択中", "両端", "重み", "採用回数", "暫定分類"].forEach((t, i) =>
      text(75 + i * 121, 55, t),
    );
    range(edges.length / 3).forEach((i) => {
      const y = 93 + i * 40,
        hits = read("uses")[i],
        c = !trees || hits === 0 ? dim : hits === trees ? mint : blue;
      text(75, y, (num("mask", 0) >> i) & 1 ? "●" : "·", gold);
      text(196, y, edges[3 * i] + " ─ " + edges[3 * i + 1], c);
      cell("edges", 3 * i + 2, 317, y, edges[3 * i + 2]);
      if (hits !== undefined) cell("uses", i, 438, y, hits, 52, c);
      text(
        559,
        y,
        !trees ? "–" : hits === 0 ? "不採用" : hits === trees ? "必須" : "候補",
        c,
      );
    });
  } else if (id === "beats") {
    const n = read("peak").length / 2;
    width = Math.max(640, n * 89);
    height = Math.log2(n) * 68 + 124;
    text(
      width / 2,
      20,
      "最大 / 第2最大 ・ ×最大個数　　下段 = 区間和　　子への伝播は遅延",
      mint,
    );
    const point = (i: number) => {
      const depth = Math.floor(Math.log2(i)),
        span = 2 ** depth;
      return { x: (width * (i - span + 0.5)) / span, y: 62 + 68 * depth };
    };
    for (let i = 2; i < 2 * n; i++) line(point(i >> 1), point(i), "#41536e");
    for (let i = 1; i < 2 * n; i++) {
      const { x, y } = point(i),
        second = read("next")[i];
      cell(
        "peak",
        i,
        x,
        y,
        read("peak")[i] +
          " / " +
          (second >= 0 ? second : "–") +
          " ×" +
          (read("count")[i] ?? 0),
        84,
        Math.abs(num("node", 0)) === i ? gold : blue,
      );
      if (read("sum").length)
        cell("sum", i, x, y + 26, "Σ " + read("sum")[i], 59, mint);
    }
  } else if (id === "lichao") {
    const lines = read("lines"),
      n = Math.max(1, num("n", 1)),
      m = Math.min(32, lines.length / 2);
    const y = (i: number, x: number) => lines[2 * i] * x + lines[2 * i + 1];
    const ends = range(m).flatMap((i) => [y(i, 0), y(i, n - 1)]),
      lo = Math.min(...ends, 0),
      hi = Math.max(...ends, 1);
    const point = (x: number, h: number) => ({
      x: 151 + (x * 452) / Math.max(1, n - 1),
      y: 182 - (117 * (h - lo)) / (hi - lo),
    });
    const stored = read("tree");
    text(320, 22, "木にある直線は色付き　緑の点 = 確認済みの最小値", mint);
    range(m).forEach((i) => {
      const c = stored.includes(i) ? colors[i % colors.length] : "#42536e";
      text(
        67,
        52 + 20 * i,
        "#" +
          i +
          "  " +
          lines[2 * i] +
          "x " +
          (lines[2 * i + 1] < 0 ? "" : "+") +
          lines[2 * i + 1],
        c,
      );
      line(point(0, y(i, 0)), point(n - 1, y(i, n - 1)), c);
    });
    read("best").forEach((h, x) => {
      const p = point(x, h);
      if (x) line(point(x - 1, read("best")[x - 1]), p, mint);
      children.push(
        <circle
          key={children.length}
          {...{ cx: p.x, cy: p.y, r: 5, fill: mint }}
        />,
      );
    });
    const start = Math.max(202, 60 + m * 20);
    row("best", "最小値", start + 15, num("x"));
    row(
      "tree",
      "直線 ID",
      start + 59,
      num("p") - 1,
      1,
      Math.max(
        1,
        stored.findLastIndex((v) => v >= 0),
      ),
    );
  } else if (id === "xortrie") {
    const edges = read("child"),
      path = read("path"),
      bits = Math.min(10, Math.max(1, num("bits", 3)));
    width = Math.max(width, 2 ** bits * 53);
    height = 105 + bits * 61;
    text(
      width / 2,
      18,
      "左 0 ・ 右 1　　 問い合わせ " +
        show("target") +
        "　最大 XOR " +
        show("answer"),
      mint,
      16,
    );
    const visit = (i: number, d: number, x: number) => {
      const p = { x, y: 62 + d * 61 };
      if (d < bits)
        for (const b of [0, 1]) {
          const c = edges[2 * i + b];
          if (c > i) {
            const u = x + ((2 * b - 1) * width) / 2 ** (d + 2);
            line(p, { x: u, y: p.y + 61 }, path.includes(c) ? gold : "#4c6282");
            visit(c, d + 1, u);
          }
        }
      cell("child", i * 2, p.x, p.y, i, 40, path.includes(i) ? gold : blue);
    };
    visit(0, 0, width / 2);
  } else if (id === "sais") {
    const inside = !!f.t,
      pass = !!f.order;
    text(
      320,
      20,
      pass
        ? "誘導ソート　L 型は左から、S 型は右から"
        : "L = 0 ・ S = 1　　L → S の境界が LMS",
      mint,
      16,
    );
    row(inside ? "t" : "text", "文字列", 60);
    const rows = pass
      ? [
          ["kind", "型"],
          ["order", "LMS 順"],
          ["begin", "先頭"],
          ["end", "末尾"],
          ["sa", "SA"],
        ]
      : inside
        ? [
            ["kind", "型"],
            ["lms", "LMS"],
            ["first", "初回 SA"],
            ["names", "縮約列"],
            ["sorted", "LMS 順"],
          ]
        : [["sa", "最終 SA"]];
    rows.forEach(([k, t], i) => row(k, t, 104 + i * 44, num("i")));
    if (!inside)
      read("sa")
        .slice(0, 32)
        .forEach((j, i) => {
          text(80, 150 + i * 23, "#" + j, blue);
          text(
            345,
            150 + i * 23,
            read("text")
              .slice(j, j + 24)
              .join(" "),
            mint,
          );
          height = Math.max(height, 174 + i * 23);
        });
  } else if (id === "bwt" || id === "fmindex") {
    const t = read("text"),
      sa = read("sa"),
      fm = id === "fmindex";
    if (fm) {
      const n = t.length + 1,
        k = num("k"),
        c = read("pattern")[k];
      text(
        320,
        20,
        "一致範囲 SA[" +
          show("l") +
          ".." +
          show("r") +
          "]　　文字 " +
          (c ?? "–"),
        mint,
        16,
      );
      row("pattern", "検索語", 59, k);
      row("last", "BWT", 101);
      row("start", "C", 143, c);
      range(4).forEach((i) =>
        row("occ", "Occ " + i, 185 + i * 40, c === i ? num("l") : -1, i * n, n),
      );
      row("sa", "SA", 350);
      read("sa").forEach((_, i) => {
        if (i >= num("l") && i < num("r"))
          text(
            119 + Math.max(49, Math.min(64, 510 / t.length)) * (i + 0.5),
            374,
            "▲",
            gold,
            10,
          );
      });
      height = 395;
    } else {
      width = Math.max(width, t.length * 48 + 180);
      text(
        width / 2,
        20,
        "SA 順に並べた巡回シフト　　右端を上から読むと BWT",
        mint,
        16,
      );
      sa.slice(0, 40).forEach((j, i) => {
        const y = 61 + i * 37;
        text(61, y, "#" + j);
        t.slice(0, 64).forEach((_, k) => {
          const at = (j + k) % t.length;
          cell(
            "text",
            at,
            115 + k * 48,
            y,
            t[at],
            41,
            k === t.length - 1 ? gold : blue,
          );
        });
      });
      row("last", "BWT", 72 + Math.min(sa.length, 40) * 37);
    }
  } else if (id === "jordan") {
    const n = v.cols ?? 1;
    text(
      320,
      22,
      "mod " +
        show("p") +
        "　　階数 " +
        show("rank") +
        "　　ピボット列 " +
        show("col"),
      mint,
      16,
    );
    range(read("a").length / n).forEach((i) =>
      row("a", "行 " + i, 67 + 43 * i, num("col"), i * n, n),
    );
    row("solution", "一意解", 85 + 43 * (n - 1));
  } else if (id === "dlog") {
    const hit = read("giant").at(-1);
    text(
      320,
      26,
      show("g") +
        "ˣ ≡ " +
        show("target") +
        "  (mod " +
        show("p") +
        ")　　 m = " +
        show("m"),
      mint,
      16,
    );
    row("baby", "gʲ", 83, read("baby").indexOf(hit ?? -1));
    row("giant", "目標 × g⁻ᵐⁱ", 135, read("giant").length - 1);
    text(320, 208, "x = i × m + j  →  " + show("answer"), gold, 18);
  } else if (id === "primitive") {
    text(
      320,
      21,
      "法 " + show("p") + "　　位数が " + (num("p", 1) - 1) + " のとき原始根",
      mint,
      16,
    );
    const n = read("orders").length;
    range(Math.ceil(n / 8)).forEach((i) => {
      range(Math.min(8, n - 8 * i)).forEach((j) =>
        text(
          119 + Math.min(64, 510 / Math.min(8, n - 8 * i)) * (j + 0.5),
          56 + 75 * i,
          j + 8 * i + 1,
        ),
      );
      row("orders", "位数", 84 + i * 75, num("g") - 1 - 8 * i, 8 * i, 8);
    });
    row("roots", "原始根", 90 + 75 * Math.ceil(n / 8));
  } else if (id === "condense" || id === "twosat") {
    const sat = id === "twosat",
      n = v.cols ?? 1,
      groups = read("component"),
      dag = read("dag");
    const count = variable("dag")?.cols ?? 0;
    const pts = range(n).map((i) => ({
      x: 175 + 124 * Math.cos((i * 2 * Math.PI) / n),
      y: 150 + 98 * Math.sin((i * 2 * Math.PI) / n),
    }));
    const other = range(count).map((i) => ({
      x: 473 + 93 * Math.cos((i * 2 * Math.PI) / count),
      y: 147 + 78 * Math.sin((i * 2 * Math.PI) / count),
    }));
    function graph(k: string, list: Point[]) {
      const size = list.length;
      list.forEach((p, i) =>
        list.forEach((q, j) => {
          if (i !== j && read(k)[i * size + j])
            line(
              p,
              q,
              num("u") === i ? gold : "#708bad",
              true,
              read(k)[j * size + i] ? 22 : 0,
            );
        }),
      );
      list.forEach((p, i) => {
        const g = k === "dag" ? i + 1 : groups[i];
        cell(
          k,
          i * size,
          p.x,
          p.y,
          k === "dag"
            ? "C" + g
            : sat
              ? (i % 2 ? "¬" : "") + "x" + Math.floor(i / 2)
              : i,
          39,
          g ? colors[(g - 1) % colors.length] : dim,
        );
      });
    }
    graph("edges", pts);
    text(
      168,
      17,
      sat ? "含意グラフ ・ 色は強連結成分" : "元のグラフ ・ 色は強連結成分",
      mint,
    );
    if (sat) {
      text(480, 23, "変数　 正 / 否定の成分　 真偽", blue);
      const answer = read("answer");
      range(Math.floor(n / 2)).forEach((i) => {
        const a = groups[2 * i],
          b = groups[2 * i + 1],
          bad = !!a && a === b;
        text(
          480,
          62 + 35 * i,
          "x" +
            i +
            "　　 " +
            (a || "–") +
            " ／ " +
            (b || "–") +
            "　　 " +
            (bad ? "矛盾" : show("ok") === "false" ? "–" : (answer[i] ?? "–")),
          bad ? "#ff8b90" : dim,
        );
      });
      height = Math.max(280, 100 + (35 * n) / 2);
    } else {
      text(475, 17, dag.length ? "縮約後の DAG" : "成分を探索中", blue);
      graph("dag", other);
      row("component", "成分", 290, num("u"));
    }
  } else if (id === "jumpdp") {
    const a = read("height"),
      dx = 79;
    width = Math.max(width, dx * a.length + 60);
    const low = Math.min(...a),
      high = Math.max(...a);
    const pts = a.map((h, i) => ({
      x: 60 + i * dx,
      y: 160 - (90 * (h - low)) / (high - low || 1),
    }));
    const path = read("path");
    read("prev").forEach((j, i) => {
      if (pts[j] && pts[i])
        line(pts[j], pts[i], path.includes(i) ? mint : "#506686", true, -28);
    });
    pts.forEach((p, i) => {
      cell("height", i, p.x, p.y, a[i], 46, path.includes(i) ? mint : blue);
      text(p.x, p.y + 28, "#" + i);
    });
    text(
      width / 2,
      14,
      "足場の高さ　　緑は復元した経路　　候補 " + show("cost"),
      mint,
    );
    row("dp", "最小費用", 229, num("i"));
    width = Math.max(width, path.length * 65 + 165);
    height = Math.max(height, 298);
    text(
      width / 2,
      273,
      "復元した経路　" + (path.slice().reverse().join(" → ") || "–"),
      mint,
      16,
    );
  } else if (id === "linkcut") {
    const a = read("forest"),
      parent = read("parent");
    width = Math.max(640, 124 * a.length);
    text(width / 2, 18, "左は元の森　　右は補助木（灰線はパスの親）", mint);
    for (const [side, list] of [a, parent].entries()) {
      const pts = list.map((_, i) => {
        let u = i;
        const seen = new Set<number>();
        while (list[u] >= 0 && !seen.has(u)) {
          seen.add(u);
          u = list[u];
        }
        return {
          x: (width * (side + (i + 0.5) / list.length)) / 2,
          y: 55 + seen.size * 46,
        };
      });
      pts.forEach((p, i) => {
        const j = list[i];
        if (pts[j])
          line(
            pts[j],
            p,
            !side || read("left")[j] === i || read("right")[j] === i
              ? mint
              : "#646c81",
          );
      });
      pts.forEach((p, i) => {
        cell(
          side ? "parent" : "forest",
          i,
          p.x,
          p.y,
          i,
          34,
          num("x") === i ? gold : blue,
        );
        height = Math.max(height, p.y + 78);
      });
    }
    row("roots", "検索結果", height - 33);
  } else if (id === "lcp") {
    const sa = read("sa"),
      a = read("text"),
      prefix = read("lcp");
    width = Math.max(640, 160 + 42 * a.length);
    height = Math.max(height, 76 + sa.length * 39);
    text(52, 24, "SA");
    text(115, 24, "LCP");
    text(300, 24, "緑は直前の行と共通の接頭辞", mint);
    sa.forEach((start, r) => {
      const y = 62 + 39 * r;
      cell("sa", r, 52, y, start, 45);
      cell("lcp", r, 115, y, prefix[r] ?? "–", 45, mint);
      a.slice(start).forEach((x, i) =>
        cell(
          "text",
          start + i,
          174 + i * 42,
          y,
          x,
          37,
          i < prefix[r] ? mint : r === num("r") ? gold : dim,
        ),
      );
    });
  } else if (id === "divide_dp" || id === "ntt") {
    const dp = id === "divide_dp",
      k = dp ? "dp" : "stages",
      n = variable(k)?.cols ?? 1;
    text(
      320,
      23,
      dp
        ? "中点 " +
            show("mid") +
            "　分割候補 " +
            show("lo") +
            " ～ " +
            show("hi") +
            "　試行 " +
            show("k")
        : "法 17　　変換幅 " + show("width") + "　　回転因子 " + show("w"),
      mint,
    );
    range(read(k).length / n).forEach((r) =>
      row(
        k,
        dp ? r + " 組" : r ? 2 ** r + " 点" : "ビット反転",
        70 + r * 44,
        dp ? num("mid") : num("u"),
        r * n,
        n,
      ),
    );
    if (dp && num("g") >= 0)
      row("opt", "分割位置", height + 14, num("mid"), num("g") * n, n);
    if (!dp) row("a", "処理中", height + 14, num("v"));
  } else {
    const config: Record<string, [string, string[][]]> = {
      egcd: [
        show("a") + " × x + " + show("b") + " × y = 余り　　商 " + show("q"),
        [
          ["rem", "余り"],
          ["x", "係数 x"],
          ["y", "係数 y"],
        ],
      ],
      miller: [
        "n = " +
          show("n") +
          "　　n − 1 = " +
          show("d") +
          " × 2^" +
          show("s") +
          "　　素数候補 " +
          show("prime"),
        [
          ["bases", "底"],
          ["tested", "使用した底"],
          ["residues", "剰余"],
        ],
      ],
      rho: [
        "n = " + show("n") + "　　gcd(|x − y|, n) = " + show("factor"),
        [
          ["slow", "1 歩ずつ"],
          ["fast", "2 歩ずつ"],
          ["gcd", "最大公約数"],
        ],
      ],
      sos: [
        "部分集合の和　　対象ビット " +
          show("bit") +
          "　　集合 " +
          show("mask"),
        [
          ["a", "入力"],
          ["sums", "累積値"],
        ],
      ],
      cht: [
        "dp[i] = min (dp[j] + (xᵢ − xⱼ)² + " +
          show("fee") +
          ")　　選択 j = " +
          show("j"),
        [
          ["x", "座標"],
          ["dp", "最小費用"],
          ["parent", "採用した j"],
          ["hull", "候補の添字"],
        ],
      ],
    };
    const [title, rows] = config[id];
    text(320, 28, title, mint, 16);
    rows.forEach(([k, name], i) =>
      row(k, name, 78 + i * 48, num(id === "sos" ? "mask" : "i")),
    );
  }
  return (
    <div className="plot atlas" style={{ display: "flex" }}>
      <svg
        aria-label={id}
        viewBox={"0 0 " + width + " " + height}
        style={{
          width: "100%",
          height: "100%",
          minWidth: width > 720 ? width : 0,
          minHeight: height > 410 ? height : 0,
        }}
      >
        <defs>
          <marker
            id={marker}
            markerWidth="6"
            markerHeight="6"
            refX="5"
            refY="3"
            orient="auto"
          >
            <path d="M0 0 L6 3 L0 6 Z" fill={dim} />
          </marker>
        </defs>
        {children}
      </svg>
    </div>
  );
}
