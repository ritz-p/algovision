import { useEffect, useRef, useState } from "react";
import { create } from "zustand";
import { useSession } from "../store";
import { inputs } from "./input";

type Target = {
  source: string;
  name: string;
  indexes: number[];
  value: number;
};
const dialog = create<{ target?: Target; error?: string }>(() => ({}));
export function editCell(
  name: string,
  scope: number,
  i: number,
  mirror?: number,
) {
  const s = useSession.getState();
  if (s.busy || s.comparing) return;
  const state = s.history.at(s.step);
  const v = state.vars.findLast((x) => x.name === name && x.scope === scope);
  const field = inputs(s.source).find((f) => f.name === name);
  const indexes = (mirror === undefined ? [i] : [i, mirror]).map(
    (k) => v?.keys?.[k] ?? -1,
  );
  const data = field?.data.flat() ?? [];
  useSession.setState({ playing: false, reverse: false });
  if (
    !field ||
    scope !== 0 ||
    state.calls.length ||
    !v ||
    indexes.some((k) => k < 0 || k >= data.length) ||
    !Array.isArray(v.value) ||
    data[indexes[0]] !== v.value[i]
  ) {
    dialog.setState({
      error:
        "この値は初期入力に対応しません。main 直下で整数を列挙した配列や行列を選んでください。",
      target: undefined,
    });
    return;
  }
  dialog.setState({
    target: { source: s.source, name, indexes, value: data[indexes[0]] },
    error: undefined,
  });
}
export function replaceCells(t: Target, value: number) {
  const field = inputs(t.source).find((f) => f.name === t.name)!;
  let k = 0;
  const raw = t.source
    .slice(field.start, field.end)
    .replace(/-?\d+/g, (a) => (t.indexes.includes(k++) ? String(value) : a));
  return t.source.slice(0, field.start) + raw + t.source.slice(field.end);
}
export function Direct() {
  const { target, error } = dialog();
  const [value, set] = useState("");
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (target || error) {
      set(String(target?.value ?? ""));
      ref.current?.showModal();
    }
  }, [target, error]);
  const valid = /^-?\d+$/.test(value) && Number.isSafeInteger(Number(value));
  return (
    <dialog
      ref={ref}
      className="studio"
      aria-label="図の入力編集"
      onClose={() => dialog.setState({ target: undefined, error: undefined })}
    >
      {error ? (
        <p role="alert">{error}</p>
      ) : (
        target && (
          <>
            <h3>{target.name} の初期値を変更</h3>
            <p>
              入力位置 {target.indexes.join(" と ")}（0 始まり・行列は行順）　
              {target.value} → {valid ? value : "整数を入力"}
            </p>
            <input
              autoFocus
              aria-label="新しい整数"
              value={value}
              onChange={(e) => set(e.target.value)}
            />
          </>
        )
      )}
      <div className="studio-row">
        <button onClick={() => ref.current?.close()}>閉じる</button>
        {target && (
          <button
            disabled={!valid || Number(value) === target.value}
            onClick={() => {
              const s = useSession.getState();
              if (s.source !== target.source) {
                dialog.setState({
                  target: undefined,
                  error: "ソースが変わりました。再度選んでください。",
                });
                return;
              }
              ref.current?.close();
              s.edit(replaceCells(target, Number(value)));
              void s.run(true);
            }}
          >
            コードに反映して再実行
          </button>
        )}
      </div>
    </dialog>
  );
}
