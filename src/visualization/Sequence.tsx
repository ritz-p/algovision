import { changes, highlights, type ViewProps } from "./model";
import { useSession } from "../store";
import { useEffect, useRef } from "react";

export function Sequence({ v, mode, event }: ViewProps) {
  const vertical = mode === "stack";
  const list = mode === "list";
  const { animate, playing, speed } = useSession();
  const delta = changes(v, event);
  const high = highlights(event, v.name);
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!host.current || !delta || vertical) return;
    host.current.scrollLeft = delta.added ? host.current.scrollWidth : 0;
  }, [delta?.added, vertical, event]);
  const outgoing =
    playing && animate && speed && delta && !delta.added ? delta : undefined;
  const end = v.value.length - 1;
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
        {v.value.length === 0 ? (
          <span className="muted">空です</span>
        ) : (
          <div className="items">
            {v.value.map((value, i) => (
              <div
                key={v.keys?.[i] ?? i}
                className={"item " + (high.includes(i) ? "hot" : "")}
                style={{ animationDuration: duration }}
              >
                <small>
                  {vertical
                    ? i === end
                      ? "Top"
                      : ""
                    : i === 0 && i === end
                      ? "Front / Back"
                      : i === 0
                        ? "Front"
                        : i === end
                          ? "Back"
                          : ""}
                </small>
                <b title={"[" + i + "] = " + value}>{value}</b>
                <span>[{i}]</span>
                {list && i !== end && <em>→</em>}
              </div>
            ))}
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
        <span>{v.value.length} 要素</span>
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
