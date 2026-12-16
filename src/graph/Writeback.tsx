import { useState, useRef, useEffect } from "react";
import { execute, cancel } from "../engine";
import { useSession } from "../store";
import { infer } from "../visualization/infer";
import { rewrite } from "./writeback";
import type { Graph } from "./search";
import { fromCode } from "./search";
export function Writeback({
  graph,
  leave,
  report,
}: {
  graph: Graph;
  leave: () => void;
  report: (s: string) => void;
}) {
  const [draft, set] = useState<ReturnType<typeof rewrite>>();
  const modal = useRef<HTMLDialogElement>(null),
    checking = useRef(false);
  const [busy, wait] = useState(false);
  useEffect(() => {
    if (draft) modal.current?.showModal();
  }, [draft]);
  useEffect(
    () => () => {
      if (checking.current) {
        checking.current = false;
        cancel();
      }
    },
    [],
  );
  async function check() {
    const { source, views, inputs, sample } = useSession.getState();
    report("");
    wait(true);
    checking.current = true;
    try {
      const patch = rewrite(source, views.primary, graph);
      const result = await execute(patch.source, inputs[sample]);
      if (!checking.current) return;
      if ("Err" in result)
        throw Error(
          "変更後 " + result.Err.line + " 行目　" + result.Err.message,
        );
      const parsed = infer(patch.source, result.Ok).primary;
      if (
        parsed?.name !== patch.name ||
        fromCode(result.Ok, parsed).weights.join() !== graph.weights.join()
      )
        throw Error("変更後のコードで同じグラフを確認できませんでした");
      if (
        useSession.getState().source !== source ||
        useSession.getState().inputs[sample] !== inputs[sample] ||
        useSession.getState().sample !== sample
      )
        throw Error("元のコードが変更されました");
      set(patch);
    } catch (e) {
      if (checking.current) report((e as Error).message);
    } finally {
      checking.current = false;
      wait(false);
    }
  }
  return (
    <>
      <button disabled={busy} onClick={() => void check()}>
        {busy ? "検証中…" : "コードに反映"}
      </button>
      {draft && (
        <dialog
          ref={modal}
          className="explorer patch"
          onCancel={(e) => {
            e.stopPropagation();
            set(undefined);
          }}
        >
          <strong>{draft.name} の初期値を置き換えます</strong>
          <p>配置、始点・終点の設定、他の変数は変更しません。</p>
          <div className="g-pair">
            <div>
              変更前<pre>{draft.old}</pre>
            </div>
            <div>
              変更後<pre>{draft.next}</pre>
            </div>
          </div>
          <div className="g-row">
            <span className="spacer" />
            <button onClick={() => set(undefined)}>キャンセル</button>
            <button
              className="run"
              onClick={() => {
                leave();
                const s = useSession.getState();
                s.edit(draft.source);
                void s.run(true);
              }}
            >
              反映して再解析
            </button>
          </div>
        </dialog>
      )}
    </>
  );
}
