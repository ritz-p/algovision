import {
  edgeLabels,
  tupleWidth,
  sequenceType,
  format,
  charText,
  charsText,
  type Event,
} from "./types";
export const labels = {
  FunctionEntered: "呼び出し",
  FunctionReturned: "復帰",
  ArrayRemove: "取り出し",
  ArraySwap: "交換",
  ArrayRead: "読み取り",
  ArrayWrite: "更新",
  ArrayCreated: "配列を作成",
  VariableDeclared: "変数を宣言",
  VariableChanged: "代入",
  Comparison: "比較",
  LoopStarted: "ループ開始",
  LoopIteration: "反復",
  LineExecuted: "行を実行",
  ConditionEvaluated: "条件判定",
  ScopeExited: "スコープ終了",
  Output: "出力",
  ExecutionFinished: "実行完了",
};
export function detail(e: Event) {
  switch (e.kind) {
    case "FunctionEntered":
      return (
        e.function +
        "(" +
        e.args.map(([key, value]) => key + " = " + format(value)).join(", ") +
        ")"
      );
    case "FunctionReturned":
      return e.function + " → " + (e.result === null ? "()" : format(e.result));
    case "ArraySwap":
      return e.name + "[" + e.left + "] ↔ " + e.name + "[" + e.right + "]";
    case "ArrayRead":
      return (
        e.name +
        "[" +
        e.index +
        "] = " +
        (e.layout === "bool"
          ? String(Boolean(e.value))
          : e.layout === "chars"
            ? charText(e.value)
            : e.value)
      );
    case "ArrayRemove":
      return e.name + "[" + e.index + "] → " + e.value;
    case "ArrayWrite":
      return (
        e.name +
        "[" +
        e.index +
        "] " +
        (e.value === null
          ? "削除"
          : "← " +
            (e.layout === "bool"
              ? String(Boolean(e.value))
              : e.layout === "chars"
                ? charText(e.value)
                : e.value))
      );
    case "Comparison":
      return (
        (e.left ? e.left.name + "[" + e.left.index + "]" : format(e.lhs)) +
        " " +
        e.op +
        " " +
        (e.right ? e.right.name + "[" + e.right.index + "]" : format(e.rhs)) +
        "   →   " +
        e.result
      );
    case "ConditionEvaluated":
      return String(e.result);
    case "ArrayCreated":
      if (tupleWidth(e.hint?.fields.kind) > 1 && Array.isArray(e.value))
        return (
          e.name +
          " = [" +
          edgeLabels(e.value, tupleWidth(e.hint?.fields.kind)).join(", ") +
          "]"
        );
      if (e.hint?.fields.kind === "Vec<bool>" && Array.isArray(e.value))
        return e.name + " = [" + e.value.map(Boolean).join(", ") + "]";
      if (!Array.isArray(e.value))
        return (
          e.name +
          "  " +
          e.value.data.length / e.value.cols +
          " × " +
          e.value.cols
        );
      return (
        e.name +
        " = " +
        (e.hint?.fields.kind === "Vec<char>"
          ? charsText(e.value)
          : format(e.value))
      );
    case "VariableDeclared":
    case "VariableChanged":
      if (e.layout === "bool" && Array.isArray(e.value))
        return e.name + " = [" + e.value.map(Boolean).join(", ") + "]";
      if (sequenceType(e.layout) && Array.isArray(e.value))
        return (
          e.name +
          " = [" +
          edgeLabels(e.value, tupleWidth(sequenceType(e.layout))).join(", ") +
          "]"
        );
      return e.name + " = " + format(e.value);
    case "Output":
      return e.text;
    default:
      return "";
  }
}
