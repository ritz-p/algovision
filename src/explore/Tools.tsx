import { watch, changedPrefix } from "./watch";
import { causalPath } from "../playback/path";
import { producer } from "../inspector/flow";
import { useMemo, useState, useEffect, useRef } from "react";
import { CirclePause, X } from "lucide-react";
import { useSession } from "../store";
import type { State } from "../playback/types";
import type { ArrayVar } from "../visualization/model";
import { keyOf } from "../inspector/flow";
import { accesses, rows } from "./activity";
import { reason } from "./explain";
import { condition } from "./condition";
import "./tools.css";

export function ConditionButton() {
  const { sample, rules, setRule, hits, seek, disabledRules, enableRule } =
    useSession();
  const [open, show] = useState(false),
    [text, edit] = useState("");
  const [watching, mode] = useState(false);
  const rule = rules[sample],
    disabled = disabledRules[sample];
  let message = "";
  if (text.trim())
    try {
      if (watching) watch(text.trim());
      else condition(text.trim());
    } catch (e) {
      message = String(e).replace("Error: ", "");
    }
  useEffect(() => show(false), [sample]);
  return (
    <>
      <button
        className={"cond-button" + (rule && !disabled ? " armed" : "")}
        title={rule ? "停止条件　" + rule : "条件付きブレークポイント"}
        aria-label="停止条件"
        onClick={() => {
          show(true);
          mode(rule.startsWith(changedPrefix));
          edit(
            rule.startsWith(changedPrefix)
              ? rule.slice(changedPrefix.length)
              : rule,
          );
          useSession.setState({ playing: false });
        }}
      >
        <CirclePause size={15} />
        条件{rule ? (disabled ? " · 無効" : " · " + hits.length) : ""}
      </button>
      {open && (
        <>
          <div className="backdrop" onClick={() => show(false)} />
          <form
            className="condition-box"
            onKeyDown={(e) => {
              if (e.key === "Escape") show(false);
            }}
            onSubmit={(e) => {
              e.preventDefault();
              if (!message) {
                setRule(
                  (text.trim() && watching ? changedPrefix : "") + text.trim(),
                );
                show(false);
              }
            }}
          >
            <div>
              <select
                aria-label="停止の種類"
                value={+watching}
                onChange={(e) => mode(e.target.value === "1")}
              >
                <option value="0">条件付きブレークポイント</option>
                <option value="1">式をウォッチ・変化で停止</option>
              </select>
              <span className="spacer" />
              <button
                type="button"
                aria-label="閉じる"
                onClick={() => show(false)}
              >
                <X size={15} />
              </button>
            </div>
            <p>
              {watching
                ? "式を常時表示し、値が変わったときに停止します。例　a[i + 1] - a[i]"
                : "条件が成立した瞬間に停止します。未宣言・範囲外は不成立として扱います。"}
            </p>
            <input
              autoFocus
              value={text}
              aria-label="停止条件式"
              onChange={(e) => edit(e.target.value)}
              placeholder="dist[4] == 5"
            />
            <small>
              例　i &gt;= 2 &amp;&amp; a[i] != 0　／　dp[2][3] &gt; 0
            </small>
            {message && <p className="error">{message}</p>}
            {rule && (
              <div className="cond-hits">
                {hits.length > 200 && "先頭 200 件を表示"}
                {hits.length
                  ? hits.slice(0, 200).map((n) => (
                      <button
                        key={n}
                        type="button"
                        onClick={() => {
                          seek(n);
                          show(false);
                        }}
                      >
                        #{n}
                      </button>
                    ))
                  : "現在の記録では該当なし"}
              </div>
            )}
            <div>
              <button
                type="button"
                onClick={() => {
                  setRule("");
                  show(false);
                }}
              >
                解除
              </button>
              {rule && (
                <button
                  type="button"
                  onClick={() => {
                    enableRule(disabled);
                    show(false);
                  }}
                >
                  {disabled ? "有効化" : "無効化"}
                </button>
              )}
              <span className="spacer" />
              <button
                className="apply-rule"
                disabled={!!message || !text.trim()}
              >
                条件を設定
              </button>
            </div>
          </form>
        </>
      )}
    </>
  );
}
export function Changes({ state }: { state: State }) {
  const {
    selection: t,
    inspectHistory: select,
    history,
    step,
    seek,
    views,
    source,
  } = useSession();
  const [showReads, filter] = useState(false);
  useEffect(() => filter(!!(t && "name" in t && t.showReads)), [t]);
  const list = useMemo(() => (t ? rows(history, t) : []), [history, t]);
  const include =
    showReads ||
    !!(t && ("line" in t || t.label?.startsWith("辺") || t.indices));
  const visible = useMemo(
    () => (include ? list : list.filter((r) => !r.read)),
    [include, list],
  );
  const descriptions = useMemo(
    () =>
      visible.length < 150
        ? visible.map(({ event }) => reason(history, event, views.primary))
        : [],
    [visible, history, views],
  );
  const host = useRef<HTMLDivElement>(null);
  let lo = 0,
    hi = visible.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (visible[mid].event.step <= step) lo = mid + 1;
    else hi = mid;
  }
  const current = lo - 1;
  const virtual = visible.length > 180,
    pitch = 285;
  const [first, scroll] = useState(0);
  const start = virtual ? Math.min(first, Math.max(visible.length - 24, 0)) : 0;
  const shown = virtual ? visible.slice(start, start + 24) : visible;
  useEffect(() => {
    const el = host.current;
    if (el && virtual) {
      el.scrollLeft = Math.max(0, current * pitch - 18);
      scroll(Math.max(0, current - 6));
      return;
    }
    if (el)
      el.scrollLeft =
        Math.max(
          0,
          (el.children[current] as HTMLElement | undefined)?.offsetLeft ?? 0,
        ) - 18;
  }, [current, t, include, virtual]);
  const v =
    t && "name" in t
      ? state.vars.find((v) => keyOf(v) === keyOf(t))
      : undefined;
  const group = t && "indices" in t && t.indices ? t.label : undefined;
  const pos = group ? "group" : t && "index" in t ? t.index : undefined;
  const lines = useMemo(() => source.split("\n"), [source]);
  return (
    <div className="change-panel">
      <div className="change-options">
        {v && (
          <button
            title="現在の値に影響した記録だけを時系列で再生"
            onClick={() => {
              const roots = Array.isArray(v.value)
                ? (pos === "group" && t && "indices" in t
                    ? (t.indices ?? [])
                    : typeof pos === "number"
                      ? [pos]
                      : v.value.map((_, i) => i)
                  ).flatMap((i) => (v.cells?.[i] ? [v.cells[i]] : []))
                : [producer(v)!];
              const route = causalPath(history, roots);
              if (route.points.length)
                useSession.setState({
                  route,
                  step: route.points[0],
                  playing: route.points.length > 1,
                  stoppedAt: undefined,
                });
            }}
          >
            依存再生
          </button>
        )}
        <select
          aria-label="履歴の対象"
          value={t && "name" in t ? keyOf(t) : ""}
          onChange={(e) => {
            const item = state.vars.find((v) => keyOf(v) === e.target.value);
            if (item) select({ name: item.name, scope: item.scope });
          }}
        >
          <option value="">
            {t && "line" in t ? "行 " + t.line : "変数を選択"}
          </option>
          {t && "name" in t && !v && (
            <option value={keyOf(t)}>{t.name}（範囲外）</option>
          )}
          {state.vars.map((v) => (
            <option key={keyOf(v)} value={keyOf(v)}>
              {v.name} · S{v.scope}
            </option>
          ))}
        </select>
        {v && Array.isArray(v.value) && (
          <select
            aria-label="履歴の要素"
            value={pos ?? ""}
            onChange={(e) =>
              select({
                name: v.name,
                scope: v.scope,
                index:
                  e.target.value === "" ? undefined : Number(e.target.value),
              })
            }
          >
            {group && (
              <option value="group" disabled>
                {group}
              </option>
            )}
            <option value="">全体</option>
            {v.value.map((_, i) => (
              <option key={i} value={i}>
                [{v.cols ? Math.floor(i / v.cols) + "][" + (i % v.cols) : i}]
              </option>
            ))}
          </select>
        )}
        {t && "name" in t && (
          <label>
            <input
              type="checkbox"
              checked={include}
              disabled={!!t.label?.startsWith("辺") || !!t.indices}
              onChange={(e) => filter(e.target.checked)}
            />
            読み取り
          </label>
        )}
      </div>
      <div
        className="change-list"
        ref={host}
        aria-label="時系列"
        onScroll={(e) => {
          if (virtual)
            scroll(
              Math.max(0, Math.floor(e.currentTarget.scrollLeft / pitch) - 6),
            );
        }}
      >
        {!visible.length && (
          <span>
            {t
              ? "該当する操作はありません"
              : "図の要素を選ぶか、エディタで Alt + クリックして行の実行履歴を表示"}
          </span>
        )}
        {virtual && start > 0 && (
          <div style={{ flex: "none", width: start * pitch - 9 }} />
        )}
        {shown.map(({ event: e, change, read }, i) => (
          <button
            key={e.step}
            style={
              virtual ? { width: pitch - 9, overflow: "hidden" } : undefined
            }
            className={
              i + start === current ? "here" : e.step > step ? "later" : ""
            }
            onClick={() => seek(e.step)}
            title={lines[e.line - 1]?.trim()}
          >
            <small>
              {t && "label" in t ? t.label : ""}　#{e.step} · L{e.line}{" "}
              {read ? "読取" : ""}
              {e.step > step ? "　未再生" : ""}
            </small>
            <code>{change}</code>
            <span>
              {(descriptions.length
                ? descriptions[i]
                : i + start === current
                  ? reason(history, e, views.primary)
                  : undefined) ?? lines[e.line - 1]?.trim()}
            </span>
          </button>
        ))}
        {virtual && visible.length > start + shown.length && (
          <div
            style={{
              flex: "none",
              width: (visible.length - start - shown.length) * pitch - 9,
            }}
          />
        )}
      </div>
    </div>
  );
}
export function AccessMap({ v }: { v: ArrayVar }) {
  const { history, step, inspectHistory } = useSession();
  const counts = useMemo(() => accesses(history, v, step), [history, v, step]);
  const [mode, set] = useState("合計");
  const data = counts.map(({ r, w }) =>
    mode === "読取" ? r : mode === "書込" ? w : r + w,
  );
  const peak = Math.max(...data, 0);
  const cols =
    v.cols ?? Math.min(10, Math.max(1, Math.ceil(Math.sqrt(data.length * 2))));
  return (
    <div className="access-view">
      <div>
        {["合計", "読取", "書込"].map((m) => (
          <button key={m} aria-pressed={mode === m} onClick={() => set(m)}>
            {m}
          </button>
        ))}
        <span className="spacer" />低 <i /> 高　最大 {peak} 回
      </div>
      <div className="access-scroll">
        <div
          style={{
            gridTemplateColumns: "repeat(" + cols + ",minmax(48px,1fr))",
          }}
        >
          {data.map((count, i) => {
            const label =
              v.name +
              "[" +
              (v.cols ? Math.floor(i / cols) + "][" + (i % cols) : i) +
              "]";
            return (
              <button
                key={i}
                title={
                  label +
                  " = " +
                  v.value[i] +
                  "　読取 " +
                  counts[i].r +
                  " 回　書込 " +
                  counts[i].w +
                  " 回"
                }
                onClick={() =>
                  inspectHistory({
                    name: v.name,
                    scope: v.scope,
                    index: i,
                    showReads: true,
                  })
                }
                style={{
                  backgroundColor: count
                    ? "hsl(" +
                      (208 - (48 * count) / peak) +
                      " 61% " +
                      (22 + (45 * count) / peak) +
                      "%)"
                    : "#1b2433",
                  color: count > peak * 0.56 ? "#061e29" : "var(--ink)",
                }}
              >
                <small>{label.slice(v.name.length)}</small>
                <b>{count}</b>
              </button>
            );
          })}
        </div>
        {!data.length && "空の配列"}
      </div>
    </div>
  );
}
