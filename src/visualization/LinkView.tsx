import { mix, useMotion } from "./motion";
import { useSession } from "../store";
import { Network } from "./Network";
import { highlights, type ViewProps } from "./model";
import { layoutLinks, parentChange, type Branch } from "./structures";

function Slots({ v, event }: ViewProps) {
  const active = highlights(event, v.name);
  return (
    <div className="slot-strip">
      <span>{v.name}</span>
      {v.value.map((value, i) => (
        <span key={i} className={active.includes(i) ? "active" : ""}>
          <small>{i}</small>
          <b>{value}</b>
        </span>
      ))}
      {!v.value.length && "空"}
    </div>
  );
}
export function Structures(props: ViewProps) {
  const { mode } = props;
  if (mode === "heap")
    return (
      <>
        <Network {...props} mode="tree" />
        <Slots {...props} />
      </>
    );
  return <Links {...props} />;
}
function Links(props: ViewProps) {
  const { v, event, mode, info } = props;
  const { playing, speed, animate, focus } = useSession();
  const binary = mode === "linked";
  const { nodes, columns, depth, roots } = layoutLinks(
    v.value,
    binary ? info : undefined,
  );
  const width = Math.max(460, columns * 58),
    height = Math.max(160, 64 + depth * 61);
  const targetX = (b: Branch) =>
    width / 2 +
    (b.column - (columns - 1) / 2) *
      Math.min(100, width / Math.max(1, columns));
  const targetY = (b: Branch) =>
    height / 2 +
    (b.depth - depth / 2) * Math.min(80, (height - 54) / Math.max(1, depth));
  const changed = event?.kind === "ArrayWrite" ? event : undefined;
  const points = [...nodes.values()];
  const coords = new Map(
    points.map((b) => [
      b.id,
      { x: targetX(b) / width, y: targetY(b) / height },
    ]),
  );
  const relink =
    (changed &&
      [info.leftName, info.rightName, v.name].includes(changed.name)) ||
    (event?.kind === "VariableChanged" && event.name === info.rootName);
  const { from, t } = useMotion(
    coords,
    event?.step ?? 0,
    playing && animate && speed && relink
      ? (focus ? 370 : changed ? 330 : 70) / speed
      : 0,
  );
  const x = (b: Branch) =>
    mix((from?.get(b.id)?.x ?? coords.get(b.id)!.x) * width, targetX(b), t);
  const y = (b: Branch) =>
    mix((from?.get(b.id)?.y ?? coords.get(b.id)!.y) * height, targetY(b), t);
  const update =
    changed?.name === v.name
      ? parentChange(v.value, v.previous, changed.index)
      : "";
  const op = info.row !== undefined ? info.operations[info.row * 2] : undefined;
  const header = info.red.length
    ? "赤黒木　" + (info.target === undefined ? "" : "挿入 " + info.target)
    : binary
      ? op !== undefined
        ? (op === 1 ? "挿入 " : "削除 ") +
          (info.target ?? info.operations[info.row! * 2 + 1])
        : "二分探索木"
      : update || "親の添字をたどる";
  const active = highlights(event, v.name);
  const paint = [
    "#6ba8ff",
    "#bd9aff",
    "#6ee4b4",
    "#f0ac69",
    "#72d6eb",
    "#eb93b5",
  ];
  return (
    <>
      <div className="structure-status">
        <b>{header}</b>
        <span>
          {binary
            ? nodes.size + " ノード　高さ " + (nodes.size ? depth + 1 : 0)
            : roots.length + " 集合"}
        </span>
      </div>
      {!nodes.size ? (
        <div className="empty">
          {binary ? "空の木" : "根に到達できる要素がありません"}
        </div>
      ) : (
        <div className="scene">
          <svg
            viewBox={"0 0 " + width + " " + height}
            style={{ minWidth: width * 0.75, minHeight: height * 0.73 }}
            role="img"
            aria-label={header}
          >
            <defs>
              <marker
                id="parentArrow"
                markerWidth="6"
                markerHeight="6"
                refX="5"
                refY="3"
                orient="auto"
              >
                <path d="M0 0L6 3L0 6Z" fill="#9fbddd" />
              </marker>
            </defs>
            {points.map((b) => {
              const p =
                b.parent === undefined ? undefined : nodes.get(b.parent);
              if (!p) return null;
              const isNew = binary
                ? changed?.index === p.id &&
                  changed?.name ===
                    (b.side === "L" ? info.leftName : info.rightName)
                : changed?.index === b.id && !!update;
              const k = 21 / Math.max(21, Math.hypot(x(p) - x(b), y(p) - y(b)));
              return (
                <g key={b.id}>
                  <line
                    x1={x(b)}
                    y1={y(b)}
                    x2={x(p) + (x(b) - x(p)) * k}
                    y2={y(p) + (y(b) - y(p)) * k}
                    stroke={
                      isNew
                        ? "var(--yellow)"
                        : binary
                          ? "#576e8c"
                          : paint[b.group % paint.length]
                    }
                    strokeWidth={isNew ? 3 : 1.7}
                    markerEnd={binary ? undefined : "url(#parentArrow)"}
                  />
                  {binary && (
                    <text
                      x={(x(b) + x(p)) / 2}
                      y={(y(b) + y(p)) / 2}
                      className="weight"
                      fontSize="11"
                    >
                      {b.side}
                    </text>
                  )}
                </g>
              );
            })}
            {points.map((b) => {
              const selected =
                info.current === b.id ||
                active.includes(b.id) ||
                (binary &&
                  changed?.value === b.id &&
                  [info.leftName, info.rightName].includes(changed?.name));
              const tone = selected
                ? "var(--yellow)"
                : info.red.length
                  ? info.red[b.id]
                    ? "var(--red)"
                    : "#adbed9"
                  : binary
                    ? b.parent === undefined
                      ? "var(--mint)"
                      : "var(--blue)"
                    : paint[b.group % paint.length];
              const text = binary ? v.value[b.id] : b.id;
              return (
                <g
                  key={b.id}
                  transform={"translate(" + x(b) + " " + y(b) + ")"}
                >
                  <title>
                    {binary
                      ? "キー " + text + "　添字 " + b.id
                      : "要素 " + b.id + "　親 " + v.value[b.id]}
                  </title>
                  <circle
                    r="19"
                    fill={
                      info.red.length
                        ? info.red[b.id]
                          ? "#af2947"
                          : "#060812"
                        : "#121b2d"
                    }
                    stroke={tone}
                    strokeWidth={selected ? 3 : 1.8}
                  />
                  <circle
                    r="18"
                    fill={tone}
                    fillOpacity={info.red.length ? 0 : selected ? 0.32 : 0.13}
                  />
                  {b.parent === undefined && (
                    <circle
                      r="23"
                      stroke={tone}
                      fill="none"
                      strokeDasharray="3 3"
                    />
                  )}
                  <text
                    fill="#f6fbff"
                    fontSize={String(text).length > 3 ? 10 : 15}
                  >
                    {text}
                  </text>
                </g>
              );
            })}
          </svg>
        </div>
      )}
      {!binary && <Slots {...props} />}
    </>
  );
}
