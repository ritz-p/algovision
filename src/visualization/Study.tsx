import { type ReactNode, useId } from "react";
import { useSession } from "../store";
import { highlights } from "./model";
import { arc, useMotion } from "./motion";
import type { Props } from "./Advanced";
import { reads } from "../explore/explain";
export const studyIds = new Set([
  "edmonds",
  "push_relabel",
  "yen",
  "splay",
  "bplus",
  "wavelet",
  "persistent_uf",
  "rabin",
  "suffix_tree",
  "pal_tree",
  "digit_sum",
  "bitset",
  "reroot",
  "knuth",
  "delaunay",
  "voronoi",
  "sweep",
]);
const mint = "#67e7c4",
  gold = "#ffcc73",
  pink = "#fa92ab",
  blue = "#87baff",
  dim = "#9cacc9",
  ink = "#131d30";
const palette = [mint, blue, pink, gold, "#bb9cee", "#66d9fc", "#9cd662"];
const indices = (n: number) =>
  Array.from({ length: Math.min(1024, Math.max(0, n)) }, (_, i) => i);
type XY = { x: number; y: number };
function layout(parent: number[], keys: number[]) {
  const depth = parent.map((_, i) => {
    let d = 0,
      j = i;
    const seen = new Set<number>();
    while (parent[j] >= 0 && parent[j] !== j && !seen.has(j)) {
      seen.add(j);
      j = parent[j];
      d++;
    }
    return d;
  });
  const layers: number[][] = [];
  depth.forEach((d, i) => (layers[d] ??= []).push(i));
  const ordered = keys.map((_, i) => i).sort((a, b) => keys[a] - keys[b]);
  for (const [d, layer] of layers.entries()) {
    if (!d || !layer || !layers[d - 1]) continue;
    const previous = layers[d - 1];
    layer.sort(
      (i, j) => previous.indexOf(parent[i]) - previous.indexOf(parent[j]),
    );
  }
  const w = Math.max(
    640,
    ordered.length * 62,
    ...layers.map((l) => (l?.length ?? 0) * 96),
  );
  return {
    w,
    h: Math.max(280, layers.length * 72 + 76),
    xy: depth.map((d, i) => ({
      x: ordered.length
        ? ((ordered.indexOf(i) + 0.5) * w) / ordered.length
        : ((layers[d].indexOf(i) + 0.5) * w) / layers[d].length,
      y: 60 + d * 72,
    })),
  };
}
export function Study({
  fields: f,
  vars,
  event,
  v,
}: Pick<Props, "fields" | "vars" | "event" | "v">) {
  const { playing, speed, animate, history, inspectHistory } = useSession();
  const marker = useId(),
    id = f.atlas;
  const get = (role: string) => vars.findLast((t) => t.name === f[role]);
  const a = (role: string) => {
    const val = get(role)?.value;
    return Array.isArray(val) ? val : [];
  };
  const num = (role: string, otherwise = -1) => {
    const val = get(role)?.value;
    return typeof val === "number" ? val : otherwise;
  };
  const show = (role: string) => (get(role) ? String(num(role)) : "–");
  const active = (role: string, index: number) =>
    highlights(event, f[role]).includes(index);
  function inspect(role: string, index: number) {
    const variable = get(role);
    if (variable)
      inspectHistory({
        scope: variable.scope,
        name: variable.name,
        index,
        showReads: true,
      });
  }
  const parent =
    id === "pal_tree"
      ? a("from")
      : ["splay", "reroot", "suffix_tree"].includes(id)
        ? a("parent")
        : [];
  const tree = layout(parent, id === "splay" ? a("key") : []);
  const ms = playing && animate && speed ? Math.min(640, 320 / speed) : 0;
  const { from, t } = useMotion(
    tree.xy,
    event?.step ?? 0,
    ms && parent.length ? ms : 0,
  );
  const shapes: ReactNode[] = [];
  let w = 640,
    h = 280;
  function text(
    x: number,
    y: number,
    value: string | number,
    color = dim,
    fontSize = 14,
  ) {
    shapes.push(
      <text
        key={shapes.length}
        x={x}
        y={y}
        fill={color}
        textAnchor="middle"
        dominantBaseline="central"
        fontSize={fontSize}
      >
        {value}
      </text>,
    );
  }
  function line(p: XY, q: XY, color = "#506987", width = 2, arrow = false) {
    shapes.push(
      <line
        key={shapes.length}
        x1={p.x}
        y1={p.y}
        x2={q.x}
        y2={q.y}
        stroke={color}
        strokeWidth={width}
        markerEnd={arrow ? "url(#" + marker + ")" : undefined}
      />,
    );
  }
  function cell(
    role: string,
    i: number,
    x: number,
    y: number,
    label: string | number,
    wide = 45,
    color = blue,
  ) {
    const on = active(role, i);
    shapes.push(
      <g
        key={role + "/" + i + "/" + shapes.length}
        onClick={() => inspect(role, i)}
        style={{ cursor: "pointer" }}
      >
        <rect
          x={x - wide / 2}
          y={y - 14}
          width={wide}
          height={28}
          rx={6}
          fill={on ? "#5f461e" : ink}
          stroke={on ? gold : color}
          strokeWidth={on ? 2.5 : 1}
        />
        <text
          x={x}
          y={y}
          fill={on ? gold : "#f0f5ff"}
          textAnchor="middle"
          dominantBaseline="central"
          fontSize={Math.min(
            14,
            (1.5 * wide) / Math.max(1, String(label).length),
          )}
        >
          {label}
        </text>
      </g>,
    );
  }
  function move(p: XY, q: XY) {
    if (ms)
      shapes.push(
        <circle
          key={"dot" + event?.step + "-" + shapes.length}
          cx={q.x}
          cy={q.y}
          r={5}
          fill={gold}
        >
          <animate attributeName="cx" from={p.x} to={q.x} dur={ms + "ms"} />
          <animate attributeName="cy" from={p.y} to={q.y} dur={ms + "ms"} />
          <animate
            attributeName="opacity"
            values="1;1;0"
            dur={ms + "ms"}
            fill="freeze"
          />
        </circle>,
      );
  }
  function row(key: string, title: string, y: number, sel = -1) {
    const values = a(key),
      gap = Math.max(30, Math.min(53, 510 / Math.max(1, values.length)));
    w = Math.max(w, 110 + gap * values.length);
    h = Math.max(h, y + 24);
    text(53, y, title, dim, 13);
    values.forEach((v, i) =>
      cell(
        key,
        i,
        105 + (i + 0.5) * gap,
        y,
        v === 999 ? "∞" : v,
        gap - 4,
        i === sel ? gold : blue,
      ),
    );
  }
  if (["delaunay", "voronoi", "sweep"].includes(id)) {
    const p = a("points"),
      seg = a("segments"),
      faces = a("faces"),
      hits = a("hits");
    const pos = (x: number, y: number) => ({ x: 68 + x * 27, y: 300 - y * 22 });
    const point = (i: number) => pos(p[2 * i], p[2 * i + 1]);
    h = 354;
    for (let j = 0; j < 13; j++) line(pos(0, j), pos(18, j), "#253047", 1);
    for (let j = 0; j < 19; j++) line(pos(j, 0), pos(j, 12), "#253047", 1);
    a("owner").forEach((owner, i) => {
      if (owner < 0) return;
      const { x, y } = pos(i % 19, Math.floor(i / 19));
      shapes.push(
        <rect
          key={"region" + i}
          x={x - 13.5}
          y={y - 11}
          width={27}
          height={22}
          fill={palette[owner % palette.length]}
          opacity={active("owner", i) ? 0.9 : 0.32}
          onClick={() => inspect("owner", i)}
        />,
      );
    });
    const triangle = (tri: number[], c: string) => {
      if (tri.length === 3 && tri.every((i) => i >= 0 && i < p.length / 2))
        shapes.push(
          <polygon
            key={shapes.length}
            points={tri.map((i) => point(i).x + "," + point(i).y).join(" ")}
            fill={c}
            fillOpacity=".09"
            stroke={c}
            strokeWidth="2"
          />,
        );
    };
    for (let i = 0; i + 2 < faces.length; i += 3)
      triangle(faces.slice(i, i + 3), mint);
    if (id === "delaunay") {
      triangle([num("i"), num("j"), num("k")], gold);
      const det = num("det", 0);
      if (det && get("u") && get("v")) {
        const u = num("u") / det,
          v = num("v") / det,
          r = Math.hypot(u, v),
          c = pos(num("x") + u, num("y") + v);
        shapes.push(
          <ellipse
            key="circle"
            cx={c.x}
            cy={c.y}
            rx={27 * r}
            ry={22 * r}
            stroke={gold}
            strokeDasharray="6 4"
            fill="none"
          />,
        );
      }
    }
    indices(p.length / 2).forEach((i) => {
      const { x, y } = point(i);
      shapes.push(
        <circle
          key={"p" + i}
          cx={x}
          cy={y}
          r={10}
          fill={ink}
          stroke={num("q") === i ? gold : palette[i % palette.length]}
          strokeWidth={2}
        />,
      );
      text(x, y, i, "white", 12);
    });
    for (let i = 0; i < seg.length; i += 4)
      line(
        pos(seg[i], seg[i + 1]),
        pos(seg[i + 2], seg[i + 3]),
        a("active")[i / 4] ? mint : blue,
        3,
      );
    for (let i = 0; i + 1 < hits.length; i += 2) {
      const c = pos(hits[i], hits[i + 1]);
      shapes.push(
        <circle key={"cross" + i} cx={c.x} cy={c.y} r={6} fill={pink} />,
      );
    }
    if (num("x") >= 0 && id === "sweep")
      line(pos(num("x"), 0), pos(num("x"), 12), gold);
    text(
      320,
      335,
      id === "sweep"
        ? "走査位置 " + show("x") + "　　交差 " + Math.floor(hits.length / 2)
        : id === "delaunay"
          ? "採用した三角形 " +
            Math.floor(faces.length / 3) +
            "　　黄は候補と外接円"
          : "母点別の格子点数　" + a("area").join(" / "),
      mint,
      16,
    );
  } else if (["edmonds", "push_relabel", "yen"].includes(id)) {
    const yen = id === "yen",
      cap = a(yen ? "edge" : "cap"),
      n = v.cols ?? 0,
      values = v.value;
    const ready = yen || get(id === "edmonds" ? "flow" : "height");
    const quad = (i: number): XY =>
      n === 5
        ? [
            { x: 59, y: 123 },
            { x: 210, y: 38 },
            { x: 232, y: 206 },
            { x: 403, y: 121 },
            { x: 575, y: 123 },
          ][i]
        : {
            x: 320 - 261 * Math.cos((2 * i * Math.PI) / n),
            y: 130 - 98 * Math.sin((2 * i * Math.PI) / n),
          };
    const onPath = (role: string, i: number, j: number) =>
      a(role).some((u, k) => u === i && a(role)[k + 1] === j);
    for (let k = 0; k < cap.length; k++) {
      if (!cap[k]) continue;
      const i = Math.floor(k / n),
        j = k % n,
        p = quad(i),
        q = quad(j);
      if (!p || !q) continue;
      const dx = q.x - p.x,
        dy = q.y - p.y,
        r = Math.hypot(dx, dy) || 1;
      const selected =
        active(yen ? "edge" : "res", k) || (num("u") === i && num("v") === j);
      const c = selected
        ? gold
        : yen
          ? onPath("second", i, j)
            ? pink
            : onPath("best", i, j)
              ? mint
              : dim
          : ready && values[k] < cap[k]
            ? mint
            : dim;
      line(
        p,
        { x: q.x - (30 * dx) / r, y: q.y - (30 * dy) / r },
        c,
        selected ? 4 : 2,
        true,
      );
      cell(
        yen ? "edge" : "res",
        k,
        (p.x + q.x) / 2,
        (p.y + q.y) / 2,
        yen
          ? cap[k]
          : !ready
            ? "–"
            : cap[k] - values[k] + "/" + cap[k] + " (" + values[k] + ")",
        yen ? 29 : 62,
        c,
      );
      if (selected) move(p, q);
    }
    indices(n).forEach((i) => {
      const p = quad(i);
      cell(
        yen ? "edge" : "res",
        i * n,
        p.x,
        p.y,
        i,
        39,
        i === num("u") ? gold : blue,
      );
    });
    if (yen) {
      row("best", "最短 " + show("first"), 260);
      row("second", "第2 " + show("next"), 296);
      row("costs", "候補の費用", 332);
    } else if (id === "push_relabel") {
      row("height", "高さ", 265, num("u"));
      row("excess", "超過流量", 302, num("u"));
      text(398, 225, "流量 / 容量（残余）", dim);
    } else {
      row("queue", "探索待ち", 260);
      text(
        320,
        306,
        "流量 / 容量（残余）　　現在の流量 " +
          show("flow") +
          "　　増分 " +
          show("delta"),
        mint,
      );
      h = 330;
    }
  } else if (["splay", "reroot", "suffix_tree", "pal_tree"].includes(id)) {
    w = tree.w;
    h = tree.h;
    const xy = tree.xy.map((p, i) => (from?.[i] ? arc(from[i], p, t) : p));
    parent.forEach((p, i) => {
      if (!xy[p]) return;
      line(xy[p], xy[i], num("node") === p || num("x") === i ? gold : blue);
      if (active("parent", i) || active("dist", i)) move(xy[p], xy[i]);
    });
    const letters = (start: number, end: number) =>
      a("text")
        .slice(start, end)
        .map((x) => "abc$"[x] ?? String(x))
        .join("");
    parent.forEach((_, i) => {
      const { x, y } = xy[i];
      if (id === "pal_tree") {
        cell(
          "link",
          i,
          x,
          y,
          "#" + i + "  " + (a("len")[i] ?? "–"),
          71,
          num("last") === i ? gold : mint,
        );
        text(
          x,
          y + 23,
          (i >= 2 ? ("abc"[a("letter")[i]] ?? "–") + "　" : "") +
            "↝ " +
            (a("link")[i] ?? "–"),
          dim,
          12,
        );
      } else if (id === "suffix_tree") {
        cell(
          "parent",
          i,
          x,
          y,
          i === 0 ? "root" : letters(a("start")[i], a("end")[i]),
          78,
          a("leaf")[i] >= 0 ? mint : blue,
        );
        if (a("leaf")[i] >= 0) text(x, y + 23, "位置 " + a("leaf")[i], dim, 12);
      } else if (id === "reroot") {
        cell("parent", i, x, y, i, 37, num("v") === i ? gold : blue);
        text(
          x,
          y + 23,
          (a("size")[i] ?? "–") + " / " + (a("dist")[i] ?? "–"),
          mint,
          13,
        );
      } else
        cell(
          "key",
          i,
          x,
          y,
          a("key")[i] ?? "–",
          46,
          num("x") === i ? gold : blue,
        );
    });
    text(
      w / 2,
      18,
      id === "suffix_tree"
        ? "辺の文字列 ・ $ は終端　　追加位置 " + show("suffix")
        : id === "pal_tree"
          ? "#状態　長さ　　追加文字と接尾辞リンク ↝"
          : id === "splay"
            ? "探索キー " + show("target") + "　　親をたどって根へ"
            : "部分木の大きさ / 距離の和",
      mint,
    );
  } else if (id === "rabin") {
    const start = num("start", 0);
    w = Math.max(w, a("text").length * 40 + 120);
    for (const r of ["text", "pat"]) {
      const top = r === "text";
      text(53, top ? 45 : 84, top ? "本文" : "検索語");
      a(r).forEach((ch, i) =>
        cell(
          r,
          i,
          119 + 40 * (top ? i : i + start),
          top ? 45 : 84,
          "abcd"[ch] ?? ch,
          35,
          top && i >= start && i < start + a("pat").length ? gold : blue,
        ),
      );
    }
    text(
      320,
      126,
      "窓 " +
        show("hash") +
        "　　検索語 " +
        show("wanted") +
        "　　法 " +
        show("modulus"),
      mint,
    );
    row("windows", "窓の値", 176, start);
    row("hits", "一致位置", 222);
  } else if (id === "bplus") {
    const count = a("used").length;
    w = Math.max(640, 154 * count);
    text(w / 2, 19, "検索範囲　" + show("lo") + " ～ " + show("hi"), mint);
    indices(count).forEach((i) => {
      const x = ((i + 0.5) * w) / count;
      line({ x: w / 2, y: 58 }, { x, y: 140 }, i === num("node") ? gold : dim);
      if (a("next")[i] >= 0)
        line(
          { x: x + 54, y: 140 },
          { x: x + w / count - 61, y: 140 },
          mint,
          2,
          true,
        );
      indices(a("used")[i]).forEach((j) =>
        cell(
          "leaves",
          3 * i + j,
          x + 36 * (j - 1),
          140,
          a("leaves")[3 * i + j],
          34,
          i === num("node") ? gold : blue,
        ),
      );
    });
    a("keys").forEach((x, i) =>
      cell(
        "keys",
        i,
        w / 2 + (i - (a("keys").length - 1) / 2) * 50,
        58,
        x,
        44,
        mint,
      ),
    );
    row("found", "該当キー", 227);
  } else {
    const key = (
      {
        wavelet: "bits",
        persistent_uf: "parent",
        knuth: "dp",
        digit_sum: "dp",
        bitset: "rows",
      } as Record<string, string>
    )[id];
    const n = v.cols ?? 1,
      data = v.value,
      dx = Math.min(52, Math.max(27, 520 / n));
    w = Math.max(640, 106 + dx * n);
    const y0 = 80,
      xy = (i: number) => ({
        x: 91 + dx * ((i % n) + 0.5),
        y: y0 + Math.floor(i / n) * 33,
      });
    const title =
      id === "knuth"
        ? "分割候補 " +
          show("lo") +
          " ～ " +
          show("hi") +
          "　　試行 " +
          show("k") +
          "　　費用 " +
          show("cost")
        : id === "bitset"
          ? "目標 " + show("target") + "　　到達できる和を 1 で表示"
          : id === "wavelet"
            ? "区間 [" +
              show("lo") +
              ", " +
              show("hi") +
              ")　　残り順位 " +
              show("rank") +
              "　　答え " +
              show("answer")
            : id === "digit_sum"
              ? "上限 " +
                a("digits").join("") +
                "　　各桁の和 " +
                show("target") +
                "　　個数 " +
                show("answer")
              : "元の版 " +
                show("base") +
                "　　作成中 " +
                show("t") +
                "　　根 " +
                show("a") +
                " と " +
                show("b");
    text(w / 2, 17, title, mint);
    indices(n).forEach((i) => text(xy(i).x, 48, i, dim, 12));
    data.forEach((value, i) => {
      const { x, y } = xy(i),
        r = Math.floor(i / n),
        col = i % n;
      if (col === 0)
        text(
          46,
          y,
          id === "digit_sum"
            ? Math.floor(r / 2) + "桁 " + (r % 2 ? "未満" : "一致")
            : id === "persistent_uf"
              ? "版 " + r
              : id === "wavelet"
                ? "bit " + (2 - r)
                : r,
          dim,
          12,
        );
      const on =
        id === "knuth"
          ? r === num("i") && col === num("j")
          : id === "wavelet"
            ? r === num("d") && col >= num("lo") && col < num("hi")
            : id === "persistent_uf"
              ? r === num("base")
              : value > 0;
      cell(
        key,
        i,
        x,
        y,
        value === 999999 ? "∞" : value,
        dx - 3,
        on ? mint : "#455578",
      );
    });
    if (event?.kind === "ArrayWrite" && event.name === v.name) {
      for (const r of reads(history.events, event)
        .filter((r) => r.name === v.name && r.index !== event.index)
        .slice(-3)) {
        line(xy(r.index), xy(event.index), gold, 1.4);
        move(xy(r.index), xy(event.index));
      }
    }
    const y = y0 + Math.ceil(data.length / n) * 33 + 16;
    h = Math.max(h, y + 28);
    if (id === "wavelet") row("zeros", "各段の 0", y);
    if (id === "persistent_uf") row("groups", "集合数", y);
    if (id === "bitset") row("data", "重み", y, num("i"));
    if (id === "knuth") row("a", "山の重さ", y);
  }
  return (
    <div className="plot atlas" style={{ display: "flex" }}>
      <svg
        aria-label={id}
        viewBox={"0 0 " + w + " " + h}
        style={{
          width: "100%",
          height: "100%",
          minWidth: w > 760 ? w : 0,
          minHeight: h > 440 ? h : 0,
        }}
      >
        <defs>
          <marker
            id={marker}
            markerWidth="5"
            markerHeight="5"
            refX="4"
            refY="2.5"
            orient="auto"
          >
            <path d="M0 0L5 2.5L0 5Z" fill={dim} />
          </marker>
        </defs>
        {shapes}
      </svg>
    </div>
  );
}
