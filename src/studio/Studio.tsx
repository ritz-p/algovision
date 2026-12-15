import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { PanelsTopLeft, X } from "lucide-react";
import { useSession } from "../store";
import { Edit } from "./Edit";
import { Memo } from "./Memo";
import { save } from "./save";
import "./studio.css";
function Tools({ close }: { close: () => void }) {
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
      className={"studio " + (tab === 1 ? "wide" : "")}
      ref={dialog}
      aria-label="実験ツール"
      onCancel={close}
    >
      <div className="studio-row studio-tabs">
        {["入力編集", "再帰比較", "書き出し"].map((title, i) => (
          <button
            key={title}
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
        <button aria-label="閉じる" onClick={close}>
          <X size={18} />
        </button>
      </div>
      {tab === 0 ? (
        <Edit done={close} />
      ) : tab === 1 ? (
        <Memo />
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
            {(["png", "svg", "html"] as const).map((format) => (
              <button
                key={format}
                disabled={!history.events.length}
                onClick={async () => {
                  status("準備中…");
                  try {
                    await save(format);
                    status("ダウンロードをリクエストしました");
                  } catch (e) {
                    status(String(e));
                  }
                }}
              >
                {format === "html" ? "単独 HTML" : format.toUpperCase()}
              </button>
            ))}
          </div>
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
        title="入力編集・再帰比較・書き出し"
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
