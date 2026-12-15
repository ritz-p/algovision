import { useMemo, useState } from "react";
import {
  chars,
  initialKind,
  inputs,
  parseField,
  patchInput,
  type Field,
  type InputKind,
} from "./input";
import { useSession } from "../store";
function Tree({ values, parent }: { values: number[]; parent: boolean }) {
  const depth: number[] = [0],
    levels: number[][] = [[]];
  const prev = (i: number) => (parent ? values[i] : Math.floor((i - 1) / 2));
  values.forEach((_, i) => {
    if (i) depth[i] = depth[prev(i)] + 1;
    (levels[depth[i]] ??= []).push(i);
  });
  const w = Math.max(500, ...levels.map((l) => 55 * l.length));
  const x = (i: number) =>
    (w * (levels[depth[i]].indexOf(i) + 0.5)) / levels[depth[i]].length;
  const y = (i: number) => 25 + depth[i] * 51;
  return (
    <svg width={w} height={levels.length * 51}>
      {values.map(
        (_, i) =>
          i > 0 && (
            <line
              key={i}
              x1={x(i)}
              x2={x(prev(i))}
              y1={y(i)}
              y2={y(prev(i))}
              stroke="#7793b9"
            />
          ),
      )}
      {values.map((v, i) => (
        <g key={i}>
          <circle cx={x(i)} cy={y(i)} r={18} stroke="#71e5bd" fill="#1b3441" />
          <text x={x(i)} y={y(i) + 5} fill="#fff" textAnchor="middle">
            {parent ? i : v}
          </text>
        </g>
      ))}
    </svg>
  );
}
const raw = (f: Field, mode: InputKind) =>
  mode === "文字列"
    ? chars(f.data[0])
    : f.data.map((r) => r.join(", ")).join("\n");
function Form({ field, done }: { field: Field; done: () => void }) {
  const { edit, run, source } = useSession();
  const [mode, setMode] = useState(initialKind(field));
  const [value, set] = useState(raw(field, mode));
  let data: number[][] = [],
    error = "";
  try {
    data = parseField(field, value, mode);
  } catch (e) {
    error = (e as Error).message;
  }
  const parent = mode === "木" && field.name === "parent";
  return (
    <>
      <div className="studio-row">
        {(field.matrix
          ? (["行列"] as const)
          : (["配列", "木", "文字列"] as const)
        ).map((k) => (
          <button
            key={k}
            aria-pressed={mode === k}
            onClick={() => {
              if (mode !== k) {
                setMode(k);
                set(raw(field, k));
              }
            }}
          >
            {k}
          </button>
        ))}
      </div>
      <p>
        {mode === "文字列"
          ? "大文字 A ～ Z は 0 ～ 25、それ以外は Unicode コードポイントとして記録します。"
          : mode === "木"
            ? parent
              ? "添字が頂点、値が親です。根から順に入力します。"
              : "根から幅優先順に値を入力します。二分探索木では左を小さく、右を大きくしてください。"
            : field.matrix
              ? "列は空白かカンマ、行は改行で区切ります。"
              : "整数を空白かカンマで区切ります。"}
      </p>
      <textarea
        aria-label="入力値"
        rows={field.matrix ? 5 : 2}
        spellCheck={false}
        value={value}
        onChange={(e) => set(e.target.value)}
      />
      {error ? (
        <p role="alert">{error}</p>
      ) : (
        <div className="studio-preview">
          {mode === "木" ? (
            <Tree values={data[0]} parent={parent} />
          ) : (
            data.map((row, i) => (
              <div key={i}>
                {row.map((v, j) => (
                  <span key={j}>{v}</span>
                ))}
              </div>
            ))
          )}
        </div>
      )}
      <div className="studio-row">
        <small>
          初期値だけを下書きに反映します。関連する配列の長さや入力条件もご確認ください。
        </small>
        <button
          className="run"
          disabled={!!error}
          onClick={() => {
            done();
            edit(patchInput(source, field, data));
            void run(true);
          }}
        >
          反映して再実行
        </button>
      </div>
    </>
  );
}
export function Edit({ done }: { done: () => void }) {
  const source = useSession((s) => s.source);
  const fields = useMemo(() => inputs(source), [source]);
  const [index, choose] = useState(0),
    [key, setKey] = useState("12");
  const tree = fields.find(
    (f) =>
      f.matrix && f.name === "ops" && f.data.every((row) => row.length === 2),
  );
  const { edit, run } = useSession();
  if (!fields.length)
    return (
      <p>
        main に整数を列挙した配列がありません。例として「ナップサック DP」「木
        DP」「KMP」を選べます。
      </p>
    );
  return (
    <>
      <label>
        対象変数　
        <select
          aria-label="入力変数"
          value={index}
          onChange={(e) => choose(Number(e.target.value))}
        >
          {fields.map((f, i) => (
            <option key={i} value={i}>
              {f.name}　{f.data.length} × {f.data[0].length}
            </option>
          ))}
        </select>
      </label>
      {tree && /\blet\s+avl\s*=/.test(source) && (
        <div className="studio-row">
          <label>
            木のキー{" "}
            <input
              type="number"
              value={key}
              onChange={(e) => setKey(e.target.value)}
            />
          </label>
          {["削除", "挿入"].map((title, op) => (
            <button
              key={title}
              disabled={
                !key ||
                !Number.isSafeInteger(Number(key)) ||
                tree.data.length >= 128
              }
              onClick={async () => {
                const next = patchInput(source, tree, [
                  ...tree.data,
                  [op, Number(key)],
                ]);
                done();
                edit(next);
                await run(true);
                const state = useSession.getState();
                if (state.source === next && !state.busy)
                  state.seek(state.history.events.length);
              }}
            >
              {title}して再実行
            </button>
          ))}
        </div>
      )}
      <Form key={index} field={fields[index]} done={done} />
    </>
  );
}
