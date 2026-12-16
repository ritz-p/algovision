import { Construct } from "./Construct";
import { Practice } from "./Practice";
import { Memory } from "./Memory";
import { Theory } from "./Theory";
import { BoardSettings } from "./Board";
import { TracePanel, CallPanel } from "./TracePanel";
import { CheckPanel } from "./CheckPanel";
import { Compare } from "./Compare";
import { Quiz } from "./Quiz";
import { verified, limit } from "./archive";
import { samples, scratch } from "../samples";
import { Roles } from "./Roles";
import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { PanelsTopLeft, X } from "lucide-react";
import { useSession } from "../store";
import { Edit } from "./Edit";
import { Memo } from "./Memo";
import { save } from "./save";
import "./studio.css";
function Tools({ close }: { close: () => void }) {
  const [saving, lock] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const [tab, set] = useState(0),
    [msg, status] = useState("");
  const { history, step } = useSession();
  useEffect(() => {
    const d = dialog.current!;
    d.showModal();
    return () => d.close();
  }, []);
  return (
    <dialog
      className={
        "studio " +
        ([1, 4, 5, 8, 9, 10, 11, 13, 14].includes(tab) ? "wide" : "")
      }
      ref={dialog}
      aria-label="実験ツール"
      onCancel={(e) => {
        e.preventDefault();
        if (!saving) close();
      }}
    >
      <div className="studio-row studio-tabs">
        {[
          "入力編集",
          "再帰比較",
          "書き出し",
          "変数の役割",
          "ソート比較",
          "DP 比較",
          "学習",
          "不変条件",
          "同期パネル",
          "呼び出し",
          "原因追跡",
          "メモリ図",
          "計算量",
          "作図",
          "自作演習",
        ].map((title, i) => (
          <button
            key={title}
            disabled={saving}
            aria-pressed={tab === i}
            onClick={() => {
              set(i);
              status("");
            }}
          >
            {title}
          </button>
        ))}
        <span className="spacer" />
        <button disabled={saving} aria-label="閉じる" onClick={close}>
          <X size={18} />
        </button>
      </div>
      {tab === 13 ? (
        <Construct done={close} lock={lock} />
      ) : tab === 14 ? (
        <Practice lock={lock} />
      ) : tab === 11 ? (
        <Memory />
      ) : tab === 12 ? (
        <Theory />
      ) : tab === 8 ? (
        <BoardSettings done={close} />
      ) : tab === 9 ? (
        <CallPanel done={close} />
      ) : tab === 10 ? (
        <TracePanel done={close} />
      ) : tab === 0 ? (
        <Edit done={close} />
      ) : tab === 1 ? (
        <Memo />
      ) : tab === 7 ? (
        <CheckPanel done={close} />
      ) : tab === 6 ? (
        <Quiz done={close} />
      ) : tab === 4 || tab === 5 ? (
        <Compare key={tab} dp={tab === 5} />
      ) : tab === 3 ? (
        <Roles done={close} />
      ) : (
        <>
          <h3>
            ステップ {step} / {history.events.length}
          </h3>
          <p>
            PNG と SVG は現在の主図を保存します。表やキューなど SVG
            がない場合は表示中のパネルを描画します。HTML
            にはコード全文とすべての実行記録が含まれます。共有前に内容をご確認ください。
          </p>
          <div className="studio-row">
            {(["png", "svg", "html", "gif", "webm", "json"] as const).map(
              (format) => (
                <button
                  key={format}
                  disabled={
                    saving ||
                    !history.events.length ||
                    (history.events.at(-1)?.kind !== "ExecutionFinished" &&
                      ["json", "html"].includes(format))
                  }
                  onClick={async () => {
                    lock(true);
                    status("準備中…");
                    try {
                      await save(format, status);
                      status("ダウンロードをリクエストしました");
                    } catch (e) {
                      status(String(e));
                    } finally {
                      lock(false);
                    }
                  }}
                >
                  {format === "html" ? "単独 HTML" : format.toUpperCase()}
                </button>
              ),
            )}
          </div>
          <p>
            GIF・WebM は要点または依存再生の最大36コマを保存します。JSON
            にはコード全文・標準入力・履歴が含まれます。読み込み時は端末内の制限付き実行器で再実行して一致を確認し、自由入力に復元します。
          </p>
          <label>
            履歴 JSON を読み込む　
            <input
              type="file"
              accept=".json"
              disabled={saving}
              onChange={async (e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (!file) return;
                lock(true);
                status("検証中…");
                try {
                  if (file.size > limit) throw Error("最大 32 MiB です");
                  const data = await verified(await file.text());
                  const s = useSession.getState();
                  if (
                    ((s.drafts[scratch] !== samples[scratch].source &&
                      s.drafts[scratch] !== data.source) ||
                      (s.inputs[scratch] &&
                        s.inputs[scratch] !== data.stdin)) &&
                    !window.confirm(
                      "自由入力にある下書きと標準入力を保存した履歴に置き換えますか？",
                    )
                  ) {
                    status("キャンセルしました");
                    return;
                  }
                  s.restore(data);
                  close();
                } catch (err) {
                  status(String(err));
                } finally {
                  lock(false);
                }
              }}
            />
          </label>
          <p role="status">{msg}</p>
        </>
      )}
    </dialog>
  );
}
export function Studio() {
  const [open, show] = useState(false);
  const { setComparing, busy } = useSession();
  function toggle(value: boolean) {
    useSession.setState({ studioOpen: value });
    setComparing(value);
    show(value);
  }
  return (
    <>
      <button
        disabled={busy}
        className="studio-trigger"
        onClick={() => toggle(true)}
        title="入力編集・比較・変数の役割・学習・書き出し"
        aria-label="実験ツール"
      >
        <PanelsTopLeft size={16} />
        <span>実験ツール</span>
      </button>
      {open &&
        createPortal(<Tools close={() => toggle(false)} />, document.body)}
    </>
  );
}
