import { useId, type ReactNode } from "react";
import { useSession } from "../store";
import { highlights } from "./model";
import type { Props } from "./Advanced";
export const lessonIds = new Set([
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
          useSession
            .getState()
            .inspectHistory({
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
  if (id === "condense" || id === "twosat") {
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
