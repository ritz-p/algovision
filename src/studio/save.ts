import { capturePlot } from "../visualization/window";
import { record } from "./recording";
import { archive } from "./archive";
import { useSession } from "../store";
export async function standalone() {
  const { source, history, step, focus } = useSession.getState();
  const data = JSON.stringify({
    source,
    events: history.events,
    step,
    focus,
  }).replaceAll("<", "\\u003c");
  const { default: bundle } = await import("virtual:replay");
  return (
    '<!doctype html><html lang="ja"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'unsafe-inline\'; style-src \'unsafe-inline\'; img-src data:"><title>algovision 実行記録</title><style>' +
    bundle.css +
    '</style><body style="margin:0"><div id="root"></div><script type="application/json" id="trace">' +
    data +
    "</script><script>" +
    bundle.js.replace(/<\/script/gi, "<\\/script") +
    "</script></body></html>"
  );
}
// Queue, record and matching views use HTML cells. Reproduce the visible text
// and boxes as native SVG primitives so the PNG path needs no foreignObject.
function cellPicture() {
  const panel = document.querySelector<HTMLElement>(".visual");
  if (!panel) throw Error("表示する図がありません");
  const rect = panel.getBoundingClientRect();
  const width = Math.round(rect.width),
    height = Math.round(rect.height);
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("width", String(width));
  svg.setAttribute("height", String(height));
  function add(
    tag: string,
    attrs: Record<string, string | number>,
    text?: string,
  ) {
    const node = document.createElementNS(svg.namespaceURI, tag);
    for (const [key, val] of Object.entries(attrs))
      node.setAttribute(key, String(val));
    if (text) node.textContent = text;
    svg.append(node);
  }
  add("rect", { width, height, fill: "#111622" });
  function visit(node: Node) {
    if (node instanceof HTMLElement) {
      if (
        node.matches("select,input,textarea") ||
        !node.getClientRects().length
      )
        return;
      const r = node.getBoundingClientRect(),
        s = getComputedStyle(node);
      if (
        r.right < rect.left ||
        r.left > rect.right ||
        r.bottom < rect.top ||
        r.top > rect.bottom ||
        s.visibility === "hidden"
      )
        return;
      if (
        s.backgroundColor !== "rgba(0, 0, 0, 0)" ||
        parseFloat(s.borderWidth) > 0
      )
        add("rect", {
          x: r.x - rect.x,
          y: r.y - rect.y,
          width: r.width,
          height: r.height,
          fill: s.backgroundColor,
          rx: parseFloat(s.borderRadius) || 0,
          stroke: parseFloat(s.borderWidth) > 0 ? s.borderColor : "none",
        });
      node.childNodes.forEach(visit);
    } else if (
      node.nodeType === Node.TEXT_NODE &&
      node.textContent?.trim() &&
      node.parentElement
    ) {
      const range = document.createRange();
      range.selectNodeContents(node);
      const r = range.getBoundingClientRect(),
        s = getComputedStyle(node.parentElement);
      if (r.width)
        add(
          "text",
          {
            x: r.x - rect.x,
            y: r.y - rect.y + r.height * 0.8,
            fill: s.color,
            "font-size": s.fontSize,
            "font-family": s.fontFamily,
            "font-weight": s.fontWeight,
          },
          node.textContent,
        );
    }
  }
  visit(panel);
  return {
    width,
    height,
    svg: new Blob([new XMLSerializer().serializeToString(svg)], {
      type: "image/svg+xml;charset=utf-8",
    }),
  };
}
function picture() {
  return capturePlot(renderPicture);
}
function renderPicture() {
  const roots = Array.from(
    document.querySelectorAll<SVGSVGElement>(".visual svg:not(.lucide)"),
  ).filter((s) => s.clientWidth > 24 && s.clientHeight > 15);
  const el = roots.sort(
    (a, b) => b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight,
  )[0];
  if (!el) return cellPicture();
  const copy = el.cloneNode(true) as SVGSVGElement;
  const originals = [el, ...el.querySelectorAll("*")];
  [copy, ...copy.querySelectorAll("*")].forEach((n, i) => {
    const style = getComputedStyle(originals[i]);
    n.removeAttribute("class");
    n.removeAttribute("style");
    for (const k of [
      "fill",
      "stroke",
      "stroke-width",
      "font-size",
      "font-weight",
      "font-family",
      "opacity",
      "stroke-dasharray",
      "text-anchor",
      "dominant-baseline",
      "color",
      "visibility",
      "fill-opacity",
      "stroke-opacity",
      "stroke-linecap",
      "stroke-linejoin",
      "marker-end",
    ]) {
      const value = style
        .getPropertyValue(k)
        .replace(/url\("[^"]*#([^"]+)"\)/g, "url(#$1)");
      if (value) n.setAttribute(k, value);
    }
  });
  const vb = el.viewBox.baseVal;
  const width = vb.width || el.clientWidth,
    height = vb.height || el.clientHeight;
  if (!vb.width) copy.setAttribute("viewBox", "0 0 " + width + " " + height);
  copy.setAttribute("width", String(width));
  copy.setAttribute("height", String(height));
  const bg = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  bg.setAttribute("x", String(vb.x));
  bg.setAttribute("y", String(vb.y));
  bg.setAttribute("width", String(width));
  bg.setAttribute("height", String(height));
  bg.setAttribute("fill", "#111622");
  copy.prepend(bg);
  return {
    width,
    height,
    svg: new Blob([new XMLSerializer().serializeToString(copy)], {
      type: "image/svg+xml;charset=utf-8",
    }),
  };
}
async function imageFile(format: "png" | "svg") {
  const { svg, width, height } = picture();
  if (format === "svg") return svg;
  const url = URL.createObjectURL(svg);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const canvas = document.createElement("canvas"),
      scale = Math.min(2, 4096 / width, 4096 / height);
    canvas.width = Math.max(1, Math.round(width * scale));
    canvas.height = Math.max(1, Math.round(height * scale));
    canvas.getContext("2d")!.drawImage(img, 0, 0, canvas.width, canvas.height);
    return await new Promise<Blob>((resolve, reject) =>
      canvas.toBlob(
        (b) => (b ? resolve(b) : reject(Error("画像を変換できませんでした"))),
        "image/png",
      ),
    );
  } finally {
    URL.revokeObjectURL(url);
  }
}
export async function save(
  format: "png" | "svg" | "html" | "gif" | "webm" | "json",
  status: (msg: string) => void = () => {},
) {
  const { source, history, focus, inputs, sample } = useSession.getState();
  const step = useSession.getState().step;
  const blob =
    format === "json"
      ? new Blob(
          [archive(source, history.events, step, focus, inputs[sample])],
          {
            type: "application/json",
          },
        )
      : format === "gif" || format === "webm"
        ? await record(format, picture, status)
        : format === "html"
          ? new Blob([await standalone()], { type: "text/html;charset=utf-8" })
          : await imageFile(format);
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = "algovision-" + step + "." + format;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}
