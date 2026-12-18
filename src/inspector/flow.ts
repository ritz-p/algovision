import { cellText } from "../playback/types";
import { detail, labels } from "../playback/describe";
import type { History } from "../playback/history";
import {
  format,
  decodeValue,
  type Event,
  type Origin,
  type Variable,
  type State,
} from "../playback/types";

export type Target = { name: string; scope: number; index?: number };
export const keyOf = (t: Target) => t.scope + "/" + t.name;
export const identity = (o: Origin) => [o.step, o.arg, o.index].join("/");
export const live = (state: State) => [
  ...state.vars,
  ...state.calls.flatMap((c) => c.caller),
];
export function producer(v: Variable, index?: number): Origin | undefined {
  return index === undefined
    ? { step: v.changed, arg: v.arg }
    : v.cells?.[index];
}

export function current(
  h: History,
  step: number,
  state: State,
  pin?: Target,
): Origin | undefined {
  if (pin) {
    const v = live(state).find((v) => keyOf(v) === keyOf(pin));
    return v && producer(v, pin.index);
  }
  const e = h.events[step - 1];
  if (e?.flow || e?.kind === "Comparison") return { step };
  const recent = state.vars.reduce<Variable | undefined>(
    (a, v) => (!a || v.changed > a.changed ? v : a),
    undefined,
  );
  return recent && producer(recent);
}

function cell(name: string, i: number, cols?: number) {
  return (
    name + "[" + (cols ? Math.floor(i / cols) + "][" + (i % cols) : i) + "]"
  );
}
export function title(h: History, o: Origin): string {
  const e = h.events[o.step - 1],
    i = o.index;
  if (e.kind === "FunctionEntered" && o.arg !== undefined) {
    const [name, raw] = e.args[o.arg];
    const { value: v, cols } = decodeValue(raw);
    return i !== undefined && Array.isArray(v)
      ? cell(name, i, cols) +
          " = " +
          cellText(e.flow?.args?.[o.arg]?.kind ?? "", v[i])
      : name + " = " + format(raw);
  }
  if (e.kind === "ArraySwap" && i !== undefined) {
    const v = h.at(e.step).vars.findLast((v) => v.name === e.name);
    if (v && Array.isArray(v.value))
      return cell(e.name, i) + " = " + cellText(v.type, v.value[i]);
  }
  if (
    (e.kind === "ArrayCreated" || e.kind === "VariableChanged") &&
    i !== undefined
  ) {
    if (Array.isArray(e.value))
      return (
        cell(e.name, i) +
        " = " +
        cellText(
          e.kind === "ArrayCreated" ? (e.hint?.fields.kind ?? "") : "",
          e.value[i],
        )
      );
    if (typeof e.value === "object")
      return (
        cell(e.name, i, e.value.cols) +
        " = " +
        cellText(
          e.kind === "ArrayCreated" ? (e.hint?.fields.kind ?? "") : "",
          e.value.data[i],
        )
      );
  }
  if (e.kind === "ConditionEvaluated")
    return e.result ? "条件成立" : "条件不成立";
  if (e.kind === "ArrayWrite" || e.kind === "ArrayRead") {
    const cols = h.at(e.step).vars.findLast((v) => v.name === e.name)?.cols;
    if (cols)
      return (
        cell(e.name, e.index, cols) +
        " = " +
        (e.layout === "chars" && e.value !== null
          ? cellText("Vec<char>", e.value)
          : e.value)
      );
  }
  return detail(e) || labels[e.kind];
}
export function inputs(h: History, o: Origin): Origin[] {
  const e = h.events[o.step - 1],
    f = e?.flow;
  if (!f) return [];
  if (e.kind === "ArrayRead" || e.kind === "ArrayRemove") {
    return f.inputs.concat(f.indices ?? []);
  }
  if (e.kind === "ArraySwap") {
    const side = o.index === e.left ? 0 : 1;
    const values =
      o.index === undefined ? f.inputs : f.inputs.slice(side, side + 1);
    return values.concat(f.indices ?? []);
  }
  const args = f.args;
  const argument = o.arg === undefined ? undefined : args?.[o.arg];
  const cells = o.arg === undefined ? f.cells : argument?.cells;
  if (o.index !== undefined && cells?.[o.index]) return cells[o.index];
  const values = args
    ? o.arg === undefined
      ? args.flatMap((a) => a.inputs)
      : args[o.arg].inputs
    : f.inputs;
  // A borrowed or copied array crosses a frame boundary as a whole. Resolve a
  // selected cell at the producer's own step, even if that frame has since gone.
  if (
    o.index !== undefined &&
    values.length === 1 &&
    (e.kind === "ArrayCreated" ||
      e.kind === "VariableChanged" ||
      e.kind === "FunctionEntered" ||
      e.kind === "FunctionReturned")
  ) {
    const from = values[0],
      source = h.events[from.step - 1];
    if (source.kind === "FunctionReturned" && Array.isArray(source.result))
      return [{ ...from, index: o.index }];
    const name =
      source.kind === "FunctionEntered" && from.arg !== undefined
        ? source.args[from.arg][0]
        : "name" in source
          ? source.name
          : undefined;
    // Constructed arguments can have just one input (e.g. vec![a[1]; 2]).
    // Only a direct binding or a borrow preserves the caller's cell index.
    const direct = argument
      ? argument.direct_binding || argument.borrow
      : f.direct_binding ||
        // Older traces only recorded the expression text for ordinary copies.
        f.expression?.trim() === name ||
        (e.kind === "VariableChanged" && !f.expression);
    if (name && direct) {
      const v = h.at(from.step).vars.findLast((v) => v.name === name);
      if (v?.cells?.[o.index]) return [v.cells[o.index]];
    }
  }
  return values;
}

export function graph(h: History, root: Origin, includeGuards = true) {
  const nodes = new Map<string, { o: Origin; depth: number; label: string }>();
  const edges: { from: string; to: string; control: boolean }[] = [];
  const queue = [root];
  let partial = false;
  const seen = new Set([identity(root)]);
  for (const o of queue) {
    const e = h.events[o.step - 1],
      id = identity(o),
      f = e.flow;
    nodes.set(id, { o, depth: 0, label: title(h, o) });
    if (f?.partial || f?.args?.some((a) => a.partial)) partial = true;
    function connect(input: Origin, control = false) {
      const from = identity(input);
      if (input.step >= o.step || input.step < 1) return;
      if (!seen.has(from)) {
        if (seen.size >= 36) {
          partial = true;
          return;
        }
        queue.push(input);
        seen.add(from);
      }
      if (!edges.some((a) => a.from === from && a.to === id))
        edges.push({ from, to: id, control });
    }
    for (const input of inputs(h, o)) connect(input);
    if (includeGuards && f?.guard) connect({ step: f.guard }, true);
  }
  // All links go to older events. Longest distance keeps shared ancestors
  // strictly to the left of every consumer.
  for (const [id, n] of [...nodes].sort((a, b) => b[1].o.step - a[1].o.step)) {
    for (const edge of edges)
      if (edge.to === id) {
        const parent = nodes.get(edge.from)!;
        parent.depth = Math.max(parent.depth, n.depth + 1);
      }
  }
  return { nodes, edges, partial };
}

export function inferOperation(h: History, e: Event) {
  const data = inputs(h, { step: e.step }).map((i) => h.events[i.step - 1]);
  const op = e.flow?.operator;
  const guard = e.flow?.guard ? h.events[e.flow.guard - 1] : undefined;
  if (
    e.kind === "ArraySwap" &&
    guard?.kind === "ConditionEvaluated" &&
    guard.flow?.inputs.some((i) => {
      const read = h.events[i.step - 1];
      return (
        read.kind === "ArrayRead" &&
        read.name === e.name &&
        [e.left, e.right].includes(read.index)
      );
    })
  )
    return ["条件付き交換", "条件式で読んだ要素を交換しました。"];
  if (
    e.kind === "VariableChanged" &&
    op &&
    data.some(
      (d) =>
        (d.kind === "VariableChanged" || d.kind === "VariableDeclared") &&
        d.name === e.name,
    )
  )
    return [
      op === "+" ? "累積加算" : op === "*" ? "累積乗算" : "自己更新",
      "同じ変数の前の値を演算に使っています。",
    ];
  if (e.kind === "ArrayWrite" && e.value !== null) {
    const sources = data.flatMap((d) =>
      d.kind === "VariableDeclared" || d.kind === "VariableChanged"
        ? [d, ...inputs(h, d).map((i) => h.events[i.step - 1])]
        : [d],
    );
    const cells = new Set(
      sources.flatMap((d) =>
        d.kind === "ArrayRead" && d.name === e.name && d.index !== e.index
          ? [d.index]
          : [],
      ),
    );
    if (cells.size >= 2)
      return [
        "表の更新（DP 候補）",
        "同じ表の別の " + cells.size + " 要素を参照しています。",
      ];
    if (cells.size && guard)
      return ["条件付きの伝播", "別の要素を使い、条件に従って更新しました。"];
  }
  if (
    e.kind === "FunctionReturned" &&
    data.some((d) => d.kind === "FunctionReturned" && d.function === e.function)
  )
    return [
      "再帰結果の利用",
      "同じ関数の内側の呼び出しから戻った値を使っています。",
    ];
  if (op && data.length)
    return [
      "算術演算",
      "式の演算子 " +
        op +
        " と実行時の入力 " +
        data.length +
        " 件を検出しました。",
    ];
  return undefined;
}

export function explain(h: History, e: Event) {
  const text = title(h, { step: e.step });
  const values = inputs(h, { step: e.step })
    .slice(0, 4)
    .map((o) => title(h, o).slice(0, 70))
    .join("、");
  const prefix = values
    ? "入力は " +
      values +
      (inputs(h, { step: e.step }).length > 4 || e.flow?.partial
        ? " ほか"
        : "") +
      "。"
    : "";
  const guard = e.flow?.guard ? h.events[e.flow.guard - 1] : undefined;
  const condition =
    guard?.kind === "ConditionEvaluated"
      ? "条件「" +
        (guard.flow?.expression ?? guard.line + " 行目") +
        "」が " +
        guard.result +
        " の分岐です。"
      : "";
  const operations: Record<string, string> = {
    "+": "加算",
    "-": "減算",
    "*": "乗算",
    "/": "整数除算",
    "%": "剰余の計算",
  };
  const op = e.flow?.operator;
  switch (e.kind) {
    case "VariableDeclared":
    case "VariableChanged":
    case "ArrayWrite":
      return (
        condition +
        prefix +
        (op ? operations[op] + "の結果、" : "") +
        text +
        "。"
      );
    case "Comparison":
      return (
        prefix +
        format(e.lhs) +
        " " +
        e.op +
        " " +
        format(e.rhs) +
        " は " +
        e.result +
        " です。"
      );
    case "ConditionEvaluated":
      return (
        prefix +
        "「" +
        (e.flow?.expression ?? e.line + " 行目の条件") +
        "」は " +
        e.result +
        " です。"
      );
    case "ArraySwap":
      return condition + prefix + text + " の位置を交換しました。";
    case "ArrayRead":
      return (
        text +
        " を読み取りました。" +
        (e.flow?.inputs[0]
          ? "直近の書き込みはステップ " + e.flow.inputs[0].step + " です。"
          : "")
      );
    case "ArrayRemove":
      return text + " を取り出し、後続の要素を前に詰めました。";
    case "FunctionEntered":
      return text + " を呼び出し、新しいフレームを作りました。";
    case "FunctionReturned":
      return condition + prefix + text + " として呼び出し元へ戻りました。";
    case "Output":
      return prefix + "「" + e.text + "」を出力しました。";
    case "ScopeExited":
      return "このブロックのローカル変数を取り除きました。";
    case "LoopStarted":
      return "繰り返し処理を開始します。";
    case "LoopIteration":
      return "ループの本体を実行します。";
    case "LineExecuted":
      return e.line + " 行目の文を評価します。";
    case "ExecutionFinished":
      return "main の処理がすべて終了しました。";
    default:
      return prefix + labels[e.kind] + "　" + text;
  }
}
