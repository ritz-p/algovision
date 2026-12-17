import { changes, highlights, type ViewProps } from "./model";
import { useSession } from "../store";
import { cellText, edgeLabels, tupleWidth } from "../playback/types";
import { useEffect, useRef } from "react";

export function Sequence({ v, mode, event, info }: ViewProps) {
  const vertical = mode === "stack";
  const list = mode === "list";
  const { animate, playing, speed } = useSession();
  const width = tupleWidth(v.type);
  const pairs = width > 1;
  const items = pairs
    ? edgeLabels(v.value, width)
    : v.value.map((x) => cellText(v.type, x));
  const start =
    !pairs && mode === "queue"
      ? Math.min(v.value.length, Math.max(0, info.head ?? 0))
      : 0;
  const delta =
    start && event?.kind === "VariableChanged" && event.name === info.headName
      ? { added: false, index: 0, value: v.value[start - 1] }
      : changes(v, event);
  const high = highlights(event, v.name).map((index) =>
    pairs ? Math.floor(index / width) : index,
  );
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!host.current || !delta || vertical) return;
    host.current.scrollLeft = delta.added ? host.current.scrollWidth : 0;
  }, [delta?.added, vertical, event]);
  const outgoing =
    playing && animate && speed && delta && !delta.added ? delta : undefined;
  const end = items.length - 1;
  const label = delta
    ? delta.added
      ? vertical
        ? "Push"
        : list
          ? "追加"
          : "Enqueue"
      : vertical && delta.index === v.value.length
        ? "Pop"
        : !vertical && !list && delta.index === 0
          ? "Dequeue"
          : "削除"
    : undefined;
  const duration = playing && animate && speed ? 320 / speed + "ms" : "0ms";
  return (
    <div className={"sequence " + mode}>
      <div className="sequence-body" ref={host}>
        {v.value.length === start ? (
          <span className="muted">空です</span>
        ) : (
          <div className="items">
            {items.slice(start).map((value, offset) => {
              const i = start + offset;
              const cell = pairs ? i * width : i;
              return (
                <div
                  key={v.keys?.[cell] ?? cell}
                  data-watch={cell}
                  onClick={() =>
                    useSession.getState().inspectHistory({
                      scope: v.scope,
                      name: v.name,
                      index: cell,
                    })
                  }
                  className={"item " + (high.includes(i) ? "hot" : "")}
                  style={{ animationDuration: duration }}
                >
                  <small>
                    {vertical
                      ? i === end
                        ? "Top"
                        : ""
                      : i === start && i === end
                        ? "Front / Back"
                        : i === start
                          ? "Front"
                          : i === end
                            ? "Back"
                            : ""}
                  </small>
                  <b title={"[" + i + "] = " + value}>{value}</b>
                  <span>[{i}]</span>
                  {list && i !== end && <em>→</em>}
                </div>
              );
            })}
          </div>
        )}
      </div>
      {outgoing && (
        <div
          key={"removed" + event?.step}
          className="removed-value"
          style={{ animationDuration: duration }}
        >
          {outgoing.value}
        </div>
      )}
      <div className="sequence-note">
        <span>{items.length - start} 要素</span>
        {delta && (
          <strong
            key={event?.step}
            style={{
              color: delta.added ? "var(--mint)" : "var(--red)",
              animationDuration: duration,
            }}
          >
            {label}　{delta.value}
          </strong>
        )}
      </div>
    </div>
  );
}
