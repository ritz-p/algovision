import { useSession } from "../store";
import { format } from "../playback/types";
export function Memory() {
  const { history, step, seek } = useSession();
  const { vars, calls } = history.at(step);
  const frames = [...calls.map((c) => c.caller), vars];
  const moves = history.events.filter(
    (e) =>
      e.flow?.moved ||
      (e.kind === "FunctionEntered" && e.flow?.args?.some((a) => a.borrow)),
  );
  return (
    <>
      <h3>
        メモリ図　
        <small>
          ステップ {step} / {history.events.length}
        </small>
      </h3>
      <div className="studio-row">
        <button disabled={!step} onClick={() => seek(step - 1)}>
          前へ
        </button>
        <input
          type="range"
          aria-label="メモリのステップ"
          min={0}
          max={history.events.length}
          value={step}
          onChange={(e) => seek(+e.target.value)}
        />
        <button
          disabled={step >= history.events.length}
          onClick={() => seek(step + 1)}
        >
          次へ
        </button>
        <select
          aria-label="所有権イベント"
          value=""
          onChange={(e) => {
            if (e.target.value) seek(+e.target.value);
          }}
        >
          <option value="">移動・借用にジャンプ</option>
          {moves.slice(0, 250).map((e) => (
            <option key={e.step} value={e.step}>
              #{e.step}{" "}
              {e.flow?.moved
                ? e.flow.moved[0] + " を移動"
                : e.kind === "FunctionEntered"
                  ? e.function + " で借用"
                  : ""}
            </option>
          ))}
        </select>
      </div>
      <p>
        左は関数ごとのスタック、右は所有する動的データと参照先です。実アドレスやバイト配置は示しません。借用中の変更は関数から戻ると呼び出し元に反映されます。
      </p>
      {frames.map((list, i) => {
        const entry = calls[i - 1]?.entry;
        return (
          <section className="memory-frame" key={entry?.id ?? 0}>
            <b>
              {entry?.function ?? "main"}　#{entry?.id ?? 0}
            </b>
            {!list.length && <p>変数はありません</p>}
            {list.map((v) => {
              const a =
                entry?.id === v.scope
                  ? entry.args.findIndex(([k]) => k === v.name)
                  : -1;
              const loan = entry?.flow?.args?.[a]?.borrow;
              const heap =
                v.type === "Vec<int>" ||
                v.type === "String" ||
                v.type === "str";
              const data = format(v.value);
              return (
                <div key={v.name + ":" + v.scope} className="memory-row">
                  <code>
                    {v.movedTo ? <del>{v.name}</del> : v.name}{" "}
                    <small>
                      #{v.scope} ・ {v.type}
                    </small>
                  </code>
                  {v.movedTo ? (
                    <span>移動済み → {v.movedTo}</span>
                  ) : loan ? (
                    <strong>
                      ↳ {loan.mutable ? "&mut 可変借用" : "& 共有借用"} →{" "}
                      {loan.name} #{loan.scope}　{data}
                    </strong>
                  ) : heap ? (
                    <strong>所有 → {data}</strong>
                  ) : (
                    <code>{data}</code>
                  )}
                </div>
              );
            })}
          </section>
        );
      })}
    </>
  );
}
