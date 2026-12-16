import { variableText, type State, type Variable } from "../playback/types";
import { keyOf, type Target } from "./flow";

export function memory(state: State) {
  const frames = [...state.calls.map((c) => c.caller), state.vars];
  const heap: Variable[] = [];
  const stack = frames.map((vars, i) => {
    const entry = state.calls[i - 1]?.entry;
    const rows = vars.map((v) => {
      const param =
        entry?.id === v.scope
          ? entry.args.findIndex(([name]) => name === v.name)
          : -1;
      const borrow = entry?.flow?.args?.[param]?.borrow;
      const owner =
        Array.isArray(v.value) && !borrow && /^(Vec|HashMap)/.test(v.type);
      if (owner) heap.push(v);
      const target = borrow
        ? (borrow.mutable ? "&mut " : "& ") +
          borrow.name +
          " · S" +
          borrow.scope
        : owner
          ? "H" + heap.length
          : undefined;
      return { v, borrow, target };
    });
    return { name: entry ? entry.function + " #" + entry.id : "main", rows };
  });
  return { stack, heap };
}

export function Memory({
  state,
  select,
  selected,
}: {
  state: State;
  select: (v: Target) => void;
  selected?: Target;
}) {
  const { stack, heap } = memory(state);
  const active = (v: Variable) =>
    selected && keyOf(selected) === keyOf(v) ? "chosen" : "";
  return (
    <div className="memory-view">
      <div className="mem-caption">
        スタック <small>呼び出し中 {stack.length}</small>
      </div>
      {stack
        .slice()
        .reverse()
        .map(({ name, rows }) => (
          <div key={name} className="mem-frame">
            <b>{name}</b>
            {!rows.length && <small>変数なし</small>}
            {rows.map(({ v, borrow, target }) => (
              <button
                key={keyOf(v)}
                className={active(v)}
                onClick={() => select(v)}
                title={v.type + "　" + variableText(v)}
              >
                <small>S{v.scope}</small>
                <code>{v.name}</code>
                {target ? (
                  <span className={borrow ? "reference" : ""}>→ {target}</span>
                ) : (
                  <code>{variableText(v)}</code>
                )}
                {borrow && <code>{variableText(v)}</code>}
              </button>
            ))}
          </div>
        ))}
      <div className="mem-caption">
        ヒープ <small>所有データ {heap.length}</small>
      </div>
      {!heap.length && (
        <div className="mem-note">動的な配列・コレクションはありません</div>
      )}
      {heap.map((v, i) => (
        <button
          className={"heap-row " + active(v)}
          key={keyOf(v)}
          onClick={() => select(v)}
          title={variableText(v)}
        >
          <span>H{i + 1}</span>
          <code>{v.name}</code>
          <code>{variableText(v)}</code>
        </button>
      ))}
      <div className="mem-note">
        教育用の概念図です。S はスコープ、H
        はこの時点の所有データを示します。参照は呼び出し元を指し、&amp;mut
        の更新は復帰後に反映されます。
      </div>
    </div>
  );
}
