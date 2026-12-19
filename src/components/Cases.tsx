import {
  serializeBundle,
  parseBundle,
  bundleLimit,
  type Settings,
} from "../editor/caseBundle";
import { importPairs, retrySets, retryIndices } from "../editor/caseFiles";
import { useState, useRef, useEffect } from "react";
import { cancel } from "../engine";
import {
  savedCases,
  savedSettings,
  saveCases,
  maxCaseInput,
  maxCaseOutput,
} from "../editor/caseStorage";
import { randomTest } from "../editor/randomTest";
import { shrink } from "../editor/shrink";
import { CaseTools } from "./CaseTools";
import {
  benchmark,
  type Measurement,
  type Format,
} from "../editor/experiments";
import type { CompareOptions } from "../editor/inputLab";
import { keyOf } from "../editor/workspace";
import { samples } from "../samples";
import { useSession } from "../store";
import {
  type TestCase,
  type Result,
  newCase,
  loadCases,
  runCases,
  byteLength,
  maxBytes,
} from "../editor/inputLab";
import "./cases.css";

export function Cases({ close }: { close: (replay?: boolean) => void }) {
  const s = useSession();
  const local = keyOf(s, s.sample);
  const [problem, pick] = useState(
    () => localStorage.getItem("algovision.selected." + local) ?? "",
  );
  const key = problem
    ? "algovision.problem.v1." + problem
    : "algovision.cases.v1." + local;
  function choose(name: string) {
    localStorage.setItem("algovision.selected." + local, name);
    pick(name);
  }
  return (
    <CaseGroup
      key={key}
      storageKey={key}
      problem={problem}
      choose={choose}
      close={close}
    />
  );
}
function CaseGroup({
  storageKey: key,
  problem,
  choose,
  close,
}: {
  storageKey: string;
  problem: string;
  choose: (name: string) => void;
  close: (replay?: boolean) => void;
}) {
  const s = useSession();
  const stdin = s.inputs[s.sample];
  const prior = retrySets.get(key);
  const [retry, mark] = useState(prior?.indices ?? []);
  const [groupName, rename] = useState(problem);
  const [groups] = useState<string[]>(() => {
    try {
      return JSON.parse(localStorage.getItem("algovision.problems") ?? "[]");
    } catch {
      return [];
    }
  });
  const bundle = useRef<HTMLInputElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  function switchGroup(name: string) {
    if (name === problem || running || pending || warning || refWarning) return;
    try {
      if (name && !groups.includes(name))
        localStorage.setItem(
          "algovision.problems",
          JSON.stringify([...groups, name]),
        );
      remember();
      choose(name);
    } catch {
      notify("問題名を保存できません");
    }
  }
  async function importCases(files: File[]) {
    if (!files.length) return;
    const blank =
      items.length === 1 &&
      !items[0].stdin &&
      !items[0].expected &&
      !items[0].judge &&
      items[0].name === newCase(1).name;
    const base = blank ? [] : items;
    setTask("import");
    busy(true);
    try {
      const extra = await importPairs(files, 32 - base.length);
      await save([...base, ...extra]);
      if (blank) {
        show([]);
        mark([]);
      }
      select(base.length);
      notify(extra.length + " 件を読み込みました");
    } catch (e) {
      notify(String(e));
    } finally {
      busy(false);
    }
  }
  const [items, setItems] = useState(() => loadCases(key, stdin));
  const [loading, loaded] = useState(true),
    [pending, saving] = useState(false);
  const revision = useRef(0);
  useEffect(() => {
    let active = true;
    Promise.all([savedCases(key), savedSettings(key)])
      .then(([stored, settings]) => {
        if (active && stored?.length) setItems(stored);
        if (active && settings && !prior) applySettings(settings);
      })
      .catch(() => {
        if (active) warn("ケースの保存領域を開けませんでした");
      })
      .finally(() => {
        if (active) loaded(false);
      });
    return () => {
      active = false;
    };
  }, [key]);
  const [index, select] = useState(0);
  const [results, show] = useState<(Result | undefined)[]>([]);
  const [running, busy] = useState(false);
  const [warning, warn] = useState("");
  const [mode, setMode] = useState<CompareOptions["mode"]>(
      prior?.mode ?? "exact",
    ),
    [epsilon, setEpsilon] = useState(prior?.epsilon ?? "0.000001");
  const [tools, configure] = useState(false),
    [points, plot] = useState<Measurement[]>([]);
  const [reference, setReference] = useState(prior?.reference ?? false);
  const [refWarning, refWarn] = useState("");
  const [code, setCode] = useState(() => {
    try {
      return localStorage.getItem(key + ".reference") ?? "";
    } catch {
      return "";
    }
  });
  const [preferFast, speed] = useState(prior?.fast ?? false);
  const large = items.some((c) => byteLength(c.stdin) > maxBytes);
  const fast = large || preferFast;
  const [message, notify] = useState("");
  const [task, setTask] = useState<
    "cases" | "bench" | "shrink" | "random" | "import"
  >("cases");
  const invalid =
    mode === "numeric" &&
    (!epsilon.trim() || !Number.isFinite(+epsilon) || +epsilon < 0);
  const token = useRef(0),
    dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = dialog.current!;
    d.showModal();
    return () => {
      token.current++;
      d.close();
    };
  }, []);
  const item = items[index],
    answer = results[index];
  const oversized = (c: TestCase) =>
    byteLength(c.stdin) > maxCaseInput ||
    byteLength(c.expected) > maxCaseOutput;
  async function save(next: TestCase[], patch: Partial<Settings> = {}) {
    setItems(next);
    const version = ++revision.current;
    saving(true);
    try {
      if (next.some(oversized))
        throw Error(
          "標準入力は4 MiB、期待出力は1 MiB以内です。未保存の変更があります。",
        );
      await saveCases(key, next, {
        mode: mode ?? "exact",
        epsilon,
        fast: preferFast,
        ...patch,
      });
      if (version === revision.current) warn("");
    } catch (e) {
      if (version === revision.current)
        warn("保存できませんでした　" + String(e));
    } finally {
      if (version === revision.current) saving(false);
    }
  }
  function applySettings(settings: Settings) {
    setMode(settings.mode);
    setEpsilon(settings.epsilon);
    speed(settings.fast);
  }
  function exportGroup() {
    try {
      const json = serializeBundle(problem, items, {
        mode: mode ?? "exact",
        epsilon: mode === "numeric" ? epsilon : "0.000001",
        fast: preferFast,
      });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(
        new Blob([json], { type: "application/json" }),
      );
      a.download =
        (problem || "cases").replace(/[^\p{L}\p{N}_.-]/gu, "_") + ".cases.json";
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    } catch (e) {
      notify(String(e));
    }
  }
  async function importGroup(file: File) {
    busy(true);
    setTask("import");
    try {
      if (file.size > bundleLimit) throw Error("JSON は 192 MiB までです");
      const data = parseBundle(
        new TextDecoder("utf-8", { fatal: true }).decode(
          await file.arrayBuffer(),
        ),
      );
      if (
        !window.confirm(
          (data.problem || "ファイル専用") +
            " の " +
            data.items.length +
            " 件と判定設定で「" +
            (problem || "このファイル専用") +
            "」の " +
            items.length +
            " 件を置き換えますか？",
        )
      )
        return;
      await saveCases(key, data.items, data.settings);
      setItems(data.items);
      applySettings(data.settings);
      setReference(false);
      retrySets.delete(key);
      show([]);
      mark([]);
      select(0);
      plot([]);
      warn("");
      notify(data.items.length + " 件と比較設定を読み込みました");
    } catch (e) {
      notify(String(e));
    } finally {
      busy(false);
    }
  }
  function change(patch: Partial<TestCase>) {
    save(items.map((c, i) => (i === index ? { ...c, ...patch } : c)));
    if (patch.name === undefined) mark(retry.filter((i) => i !== index));
    if (patch.name === undefined)
      show(results.map((r, i) => (i === index ? undefined : r)));
  }
  function add() {
    save([...items, newCase(items.length + 1)]);
    select(items.length);
  }
  async function measure(kind: Format, n: number, seed: number, base: number) {
    const id = ++token.current;
    busy(true);
    setTask("bench");
    plot([]);
    await benchmark(
      s.source,
      kind,
      n,
      seed,
      base,
      () => id === token.current,
      (p) => plot((old) => [...old, p]),
    );
    if (id === token.current) busy(false);
  }
  function replay(step?: number) {
    if (dismiss(true)) {
      s.edit(s.source, item.stdin);
      void s.run(false, step);
    }
  }
  function remove() {
    if (!window.confirm("選択中のケースを削除しますか？")) return;
    const next = items.filter((_, i) => i !== index);
    save(next.length ? next : [newCase(1)]);
    mark(retry.filter((i) => i !== index).map((i) => (i > index ? i - 1 : i)));
    show(Array.from(results).filter((_, i) => i !== index));
    select(Math.max(0, index - 1));
  }
  function stop() {
    if (running) {
      if (task === "shrink") notify("縮小を中断しました");
      if (task === "random") notify("ランダムテストを中断しました");
      token.current++;
      cancel();
      busy(false);
    }
  }
  function remember() {
    if (!loading && !warning && !refWarning)
      retrySets.set(key, {
        indices: retryIndices(results, retry),
        mode: mode ?? "exact",
        epsilon,
        reference,
        fast: preferFast,
      });
  }
  function dismiss(replay = false) {
    if (pending || (running && task === "import")) return false;
    if (
      (warning || refWarning) &&
      !window.confirm("保存できなかった変更を破棄しますか？")
    )
      return false;
    remember();
    stop();
    close(replay);
    return true;
  }
  async function reduceWA() {
    const id = ++token.current;
    setTask("shrink");
    busy(true);
    try {
      const found = await shrink(
        s.source,
        item,
        { mode, tolerance: +epsilon, reference: code, fast },
        () => id === token.current,
        (n) => notify("縮小中　" + n + " / 64"),
      );
      if (id !== token.current) return;
      if (!found) {
        notify("不一致を保つ小さな候補は見つかりませんでした");
        return;
      }
      save([...items, found.item]);
      show((old) => {
        const a = old.slice();
        a[items.length] = found.answer;
        return a;
      });
      select(items.length);
      notify(
        "縮小ケースを追加しました　" +
          byteLength(item.stdin) +
          " → " +
          byteLength(found.item.stdin) +
          " B",
      );
    } finally {
      if (id === token.current) busy(false);
    }
  }
  async function trials(
    kind: Format,
    n: number,
    seed: number,
    base: number,
    count: number,
  ) {
    const id = ++token.current;
    busy(true);
    setTask("random");
    try {
      const found = await randomTest(
        s.source,
        { mode, tolerance: +epsilon, reference: code, fast },
        kind,
        n,
        seed,
        base,
        count,
        () => id === token.current,
        notify,
      );
      if (id !== token.current || !found) return;
      notify(found.message);
      if (!found.trials.length) return;
      save([...items, ...found.trials.map((t) => t.item)]);
      show((old) => {
        const a = old.slice();
        found.trials.forEach((t, i) => (a[items.length + i] = t.answer));
        return a;
      });
      select(items.length + found.trials.length - 1);
      configure(false);
    } catch (e) {
      if (id === token.current) notify(String(e));
    } finally {
      if (id === token.current) busy(false);
    }
  }
  const failures = retryIndices(results, retry).filter((i) => items[i]);
  const [current, progress] = useState(-1);
  async function run(onlyFailed = false) {
    notify("");
    const id = ++token.current;
    setTask("cases");
    const indices = onlyFailed ? failures : items.map((_, i) => i);
    if (!onlyFailed) {
      show([]);
      mark([]);
    } else {
      mark(indices);
      show(results.map((r, i) => (indices.includes(i) ? undefined : r)));
    }
    progress(indices[0]);
    busy(true);
    await runCases(
      s.source,
      indices.map((i) => items[i]),
      () => id === token.current,
      (i, r) => {
        progress(indices[i + 1] ?? -1);
        show((old) => {
          const a = old.slice();
          a[indices[i]] = r;
          return a;
        });
      },
      undefined,
      {
        mode,
        fast,
        tolerance: +epsilon,
        reference: reference ? code : undefined,
      },
    );
    if (id === token.current) {
      busy(false);
      if (onlyFailed) notify(indices.length + " 件を再実行しました");
    }
  }
  const done = results.filter(Boolean).length;
  return (
    <dialog
      ref={dialog}
      className="cases"
      aria-label="テストケース"
      onCancel={(e) => {
        e.preventDefault();
        dismiss();
      }}
    >
      <div className="case-top">
        <strong>テストケース</strong>
        <span>
          {samples[s.sample]?.name ??
            s.tabs.find((t) => t.slot === s.sample)?.name}
        </span>
        <button
          disabled={pending}
          aria-label="テストケースを閉じる"
          onClick={() => dismiss()}
        >
          閉じる ×
        </button>
      </div>
      {loading ? (
        <div className="case-top">ケースを読み込んでいます…</div>
      ) : (
        <>
          <div className="problem-bar">
            <label>
              問題{" "}
              <select
                aria-label="保存先の問題"
                value={problem}
                disabled={running || pending || !!warning || !!refWarning}
                onChange={(e) => switchGroup(e.target.value)}
              >
                <option value="">このファイル専用</option>
                {groups.map((g) => (
                  <option key={g}>{g}</option>
                ))}
              </select>
            </label>
            <input
              placeholder="例　ABC 420 A"
              aria-label="新しい問題名"
              maxLength={64}
              value={groupName}
              disabled={running}
              onChange={(e) => rename(e.target.value)}
            />
            <button
              disabled={
                running ||
                pending ||
                !!warning ||
                !!refWarning ||
                !groupName.trim() ||
                groupName.trim() === problem
              }
              onClick={() => switchGroup(groupName.trim())}
            >
              作成・切替
            </button>
            <input
              hidden
              ref={picker}
              type="file"
              multiple
              accept=".in,.out,.txt"
              aria-label="入出力ファイル"
              onChange={(e) => {
                const f = Array.from(e.target.files ?? []);
                e.target.value = "";
                void importCases(f);
              }}
            />
            <button
              disabled={running || pending}
              title="同名の .in と .out をまとめて追加します"
              onClick={() => picker.current?.click()}
            >
              .in / .out 読込
            </button>
          </div>
          <div className="judge-bar">
            <input
              type="file"
              accept=".json"
              hidden
              ref={bundle}
              aria-label="テストケース JSON"
              onChange={(e) => {
                const f = e.target.files?.[0];
                e.target.value = "";
                if (f) void importGroup(f);
              }}
            />
            <button
              disabled={running || pending || !!warning}
              onClick={() => bundle.current?.click()}
            >
              JSON 読込
            </button>
            <button
              disabled={running || pending || invalid}
              title="入力・期待出力と比較設定を保存します。参照コードは含みません"
              onClick={exportGroup}
            >
              JSON 保存
            </button>
            <select
              aria-label="比較方法"
              disabled={running}
              value={mode}
              onChange={(e) => {
                const mode = e.target.value as Settings["mode"];
                setMode(mode);
                void save(items, { mode });
                mark([]);
                show([]);
              }}
            >
              <option value="exact">厳密比較</option>
              <option value="words">空白差を無視</option>
              <option value="numeric">数値の誤差を許容</option>
            </select>
            {mode === "numeric" && (
              <label>
                絶対誤差{" "}
                <input
                  type="number"
                  min="0"
                  step="any"
                  value={epsilon}
                  aria-invalid={invalid}
                  disabled={running}
                  onChange={(e) => {
                    setEpsilon(e.target.value);
                    void save(items, { epsilon: e.target.value });
                    mark([]);
                    show([]);
                  }}
                />
              </label>
            )}
            <label>
              <input
                type="checkbox"
                disabled={running}
                checked={reference}
                onChange={(e) => {
                  setReference(e.target.checked);
                  mark([]);
                  show([]);
                }}
              />{" "}
              愚直解と比較
            </label>
            <label>
              <input
                type="checkbox"
                checked={fast}
                disabled={running || large}
                onChange={(e) => {
                  speed(e.target.checked);
                  void save(items, { fast: e.target.checked });
                  mark([]);
                  show([]);
                }}
              />{" "}
              高速判定（出力のみ）
              {large && " ・ 32 KiB超のため自動選択"}
            </label>
            <button
              aria-expanded={tools}
              disabled={running}
              onClick={() => configure(!tools)}
            >
              入力生成・計測 {tools ? "▴" : "▾"}
            </button>
          </div>
          <div hidden={!tools}>
            <CaseTools
              trials={
                reference &&
                code.trim() &&
                !invalid &&
                byteLength(code) <= maxBytes
                  ? trials
                  : undefined
              }
              remaining={32 - items.length}
              running={running}
              points={points}
              measure={measure}
              add={(a) => {
                save([...items, ...a]);
                select(items.length);
                configure(false);
              }}
            />
          </div>
          {reference && (
            <div className="ref-code">
              <label>
                参照解（Rust）
                <textarea
                  aria-label="参照解"
                  disabled={running}
                  spellCheck={false}
                  placeholder="同じ標準入力で実行する Rust コード"
                  value={code}
                  onChange={(e) => {
                    setCode(e.target.value);
                    mark([]);
                    show([]);
                    try {
                      localStorage.setItem(key + ".reference", e.target.value);
                      refWarn("");
                    } catch {
                      refWarn("参照解を保存できませんでした");
                    }
                  }}
                />
              </label>
              <small>端末に自動保存 ・ 登録した期待出力は変更しません。</small>
            </div>
          )}
          <div className="case-body">
            <aside>
              <div className="case-list">
                {items.map((c, i) => (
                  <button
                    key={i}
                    aria-pressed={i === index}
                    onClick={() => select(i)}
                  >
                    <span>{c.name || "ケース " + (i + 1)}</span>
                    <b data-status={results[i]?.status}>
                      {oversized(c)
                        ? "超過"
                        : (results[i]?.status ??
                          (running && task === "cases" && current === i
                            ? "実行中"
                            : "—"))}
                    </b>
                  </button>
                ))}
              </div>
              <button disabled={running || items.length >= 32} onClick={add}>
                ＋ ケース追加
              </button>
            </aside>
            <div className="case-detail">
              <div className="case-row">
                <input
                  aria-label="ケース名"
                  maxLength={60}
                  disabled={running}
                  value={item.name}
                  onChange={(e) => change({ name: e.target.value })}
                />
                <button disabled={running} onClick={() => change({ stdin })}>
                  編集中の入力をコピー
                </button>
                <button disabled={running} onClick={remove}>
                  削除
                </button>
              </div>
              <div className="case-columns">
                <label>
                  標準入力
                  <textarea
                    aria-label="ケースの標準入力"
                    disabled={running}
                    spellCheck={false}
                    value={item.stdin}
                    onChange={(e) => change({ stdin: e.target.value })}
                  />
                </label>
                {reference ? (
                  <label>
                    参照解の出力
                    <textarea readOnly value={answer?.reference ?? ""} />
                  </label>
                ) : (
                  <label>
                    <span>
                      期待出力　
                      <input
                        type="checkbox"
                        aria-label="出力を判定"
                        disabled={running}
                        checked={item.judge}
                        onChange={(e) => change({ judge: e.target.checked })}
                      />{" "}
                      判定する
                    </span>
                    <textarea
                      aria-label="期待出力"
                      disabled={running}
                      spellCheck={false}
                      placeholder="入力すると判定が有効になります"
                      value={item.expected}
                      onChange={(e) =>
                        change({ expected: e.target.value, judge: true })
                      }
                    />
                  </label>
                )}
              </div>
              <div className="case-row">
                実際の出力 <b data-status={answer?.status}>{answer?.status}</b>
                <span className="case-error">{answer?.detail}</span>
                {answer?.difference && (
                  <button
                    disabled={running || pending}
                    onClick={() => replay(answer.difference?.actual.step)}
                  >
                    最初の差へ　{answer.difference.target} #
                    {answer.difference.actual.step}
                  </button>
                )}
              </div>
              <pre>
                {answer
                  ? answer.actual || "（出力なし）"
                  : "一括実行するとここに結果を表示します"}
                {answer?.difference && (
                  <span className="diff-lines">
                    {(["actual", "reference"] as const).map((side) => {
                      const d = answer.difference![side];
                      return (
                        <span key={side}>
                          <b>
                            {side === "actual" ? "実行" : "参照解"}　{d.line} 行
                            #{d.step}　{answer.difference!.target} = {d.value}
                          </b>
                          {"\n"}
                          {(side === "actual" ? s.source : code)
                            .split("\n")
                            [d.line - 1]?.trim()
                            .slice(0, 120)}
                          {"\n"}
                          {d.inputs.join("　")}
                        </span>
                      );
                    })}
                    <small>
                      同じ関数・変数・添字の更新順で照合した最初の差です。解法の違いでも差が出ます。
                    </small>
                  </span>
                )}
                {answer?.reference !== undefined &&
                  answer.status === "WA" &&
                  !answer.difference &&
                  "\n" +
                    (answer.step
                      ? "比較可能な更新に差がありません。出力を確認してください。\n"
                      : "詳細な差の追跡には通常判定を使用してください。\n")}
              </pre>
              {answer?.causes && (
                <details className="wa-trace" open>
                  <summary>
                    {answer.causes.missing
                      ? "出力不足 ・ 最後に実行した条件（参考）"
                      : "出力から原因をたどる"}
                    　{answer.causes.rows.length} 件
                  </summary>
                  <small>
                    値と分岐の依存関係を表示します。行を選ぶとその時点に移動します。
                    {answer.causes.partial
                      ? "履歴の一部を省略しています。"
                      : ""}
                  </small>
                  <div>
                    {answer.causes.rows.map((r, i) => (
                      <button
                        key={i}
                        disabled={running || pending}
                        onClick={() => replay(r.step)}
                        title={r.code}
                      >
                        <span>
                          {r.line} 行　#{r.step}
                        </span>
                        <b className={r.condition ? "branch" : ""}>{r.label}</b>
                        <code>{r.code}</code>
                        <span>
                          {answer.difference?.actual.step === r.step
                            ? "参照解と差"
                            : r.consumers.length
                              ? "→ #" + r.consumers.join(", #")
                              : ""}
                        </span>
                      </button>
                    ))}
                  </div>
                </details>
              )}
              <small>
                {mode === "exact"
                  ? "改行コードの違いと末尾の改行 1 つを無視します。"
                  : mode === "words"
                    ? "空白と改行で区切った単語を比較します。"
                    : "空白で区切った数値の絶対誤差を比較します。数値以外は単語単位で比較します。"}
              </small>
              <div className="case-error" role="alert">
                {warning} {refWarning}{" "}
                {reference && byteLength(code) > maxBytes
                  ? "参照解は32 KiB以内です。"
                  : ""}
              </div>
            </div>
          </div>
          <div className="case-bottom">
            <div>
              {message && <small aria-live="polite">{message}</small>}
              <strong aria-live="polite">
                {done} / {items.length} 件{"　"}
                {["AC", "WA", "RE", "未判定"]
                  .map(
                    (k) =>
                      k + " " + results.filter((r) => r?.status === k).length,
                  )
                  .join("　")}
              </strong>
              <small>
                {pending
                  ? "保存中…"
                  : "端末に自動保存 ・ 最大32件、入力4 MiB、期待出力1 MiB。"}{" "}
                {byteLength(item.stdin) > maxBytes &&
                  "詳細再生は32 KiB以内です。"}
              </small>
            </div>
            {reference &&
              answer?.status === "WA" &&
              byteLength(item.stdin) <= 131072 && (
                <button
                  disabled={running || items.length >= 32 || invalid}
                  onClick={reduceWA}
                  title="最大64回試し、両方の実行に成功して不一致になる入力を別ケースに追加します"
                >
                  反例を縮小
                </button>
              )}
            {reference &&
              answer?.status === "WA" &&
              byteLength(item.stdin) > 131072 && (
                <span>反例の縮小は入力 128 KiB までです</span>
              )}
            {answer?.status === "WA" && answer.step !== undefined && (
              <button
                disabled={running || oversized(item)}
                onClick={() => replay(answer.step)}
              >
                {answer.missing ? "出力不足・末尾へ" : "不一致の出力へ"} #
                {answer.step}
              </button>
            )}
            <button
              disabled={
                running ||
                pending ||
                oversized(item) ||
                byteLength(item.stdin) > maxBytes
              }
              onClick={() => replay()}
            >
              この入力で再生
            </button>
            {!running && (
              <button
                disabled={
                  !failures.length ||
                  pending ||
                  invalid ||
                  failures.some((i) => oversized(items[i])) ||
                  (reference && (!code.trim() || byteLength(code) > maxBytes))
                }
                onClick={() => run(true)}
              >
                失敗のみ再実行（{failures.length}）
              </button>
            )}
            {running && task === "import" ? (
              <span>読み込み中…</span>
            ) : running ? (
              <button className="case-run" onClick={stop}>
                一括停止
              </button>
            ) : (
              <button
                className="case-run"
                onClick={() => run()}
                disabled={
                  items.some(oversized) ||
                  invalid ||
                  (reference && (!code.trim() || byteLength(code) > maxBytes))
                }
              >
                一括実行
              </button>
            )}
          </div>
        </>
      )}
    </dialog>
  );
}
