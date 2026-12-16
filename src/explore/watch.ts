import type { Variable } from "../playback/types";
type Atom = number | boolean;
type Expr = (v: Variable[]) => Atom;
function integer(x: Atom) {
  if (typeof x !== "number" || !Number.isSafeInteger(x))
    throw Error("整数の範囲・型を確認してください");
  return x;
}
function bool(x: Atom) {
  if (typeof x !== "boolean") throw Error("真偽値が必要です");
  return x;
}
const precedence: Record<string, number> = {
  "||": 1,
  "&&": 2,
  "==": 3,
  "!=": 3,
  ">": 4,
  "<": 4,
  ">=": 4,
  "<=": 4,
  "+": 5,
  "-": 5,
  "*": 6,
  "/": 6,
  "%": 6,
};
function combine(op: string, a: Expr, b: Expr): Expr {
  return (vars) => {
    const x = a(vars);
    if (op === "&&") return bool(x) && bool(b(vars));
    if (op === "||") return bool(x) || bool(b(vars));
    const y = b(vars);
    if (typeof x !== typeof y) throw Error("両辺の型が違います");
    if (op === "==") return x === y;
    if (op === "!=") return x !== y;
    const l = integer(x),
      r = integer(y);
    if ((op === "/" || op === "%") && !r) throw Error("0 で割れません");
    switch (op) {
      case ">":
        return l > r;
      case "<":
        return l < r;
      case ">=":
        return l >= r;
      case "<=":
        return l <= r;
      case "+":
        return integer(l + r);
      case "-":
        return integer(l - r);
      case "*":
        return integer(l * r);
      case "/":
        return Math.trunc(l / r);
      default:
        return l % r;
    }
  };
}
export function watch(source: string): Expr {
  if (source.length > 240) throw Error("240 文字以内で入力してください");
  const tokens =
    source.match(
      /[\p{ID_Start}_][\p{ID_Continue}_]*|\d+|>=|<=|==|!=|&&|\|\||\S/gu,
    ) ?? [];
  let i = 0;
  function take(s: string) {
    if (tokens[i] !== s) throw Error(s + " が必要です");
    i++;
  }
  function atom(): Expr {
    const t = tokens[i++];
    if (!t) throw Error("値が必要です");
    if (t === "(") {
      const e = parse(1);
      take(")");
      return e;
    }
    if (t === "!" || t === "-") {
      const e = atom();
      return (v) => (t === "!" ? !bool(e(v)) : -integer(e(v)));
    }
    if (t === "true" || t === "false") return () => t === "true";
    if (/^\d+$/.test(t)) {
      const n = integer(Number(t));
      return () => n;
    }
    if (!/^[\p{ID_Start}_]/u.test(t))
      throw Error("変数・整数・真偽値を指定してください");
    const args: Expr[] = [];
    while (tokens[i] === "[") {
      i++;
      args.push(parse(1));
      take("]");
    }
    const len = tokens[i] === ".";
    if (len) {
      take(".");
      take("len");
      take("(");
      take(")");
    }
    return (vars) => {
      const v = vars.findLast((x) => x.name === t);
      if (!v) throw Error(t + " は未宣言です");
      if (!Array.isArray(v.value)) {
        if (len || args.length || typeof v.value === "string")
          throw Error("値の型を確認してください");
        return v.value;
      }
      const values = v.value,
        cols = v.cols;
      const shape = cols ? [values.length / cols, cols] : [values.length];
      if (args.length + Number(len) !== shape.length && !(len && !args.length))
        throw Error("添字の数を確認してください");
      let k = 0;
      args.forEach((e, j) => {
        const index = integer(e(vars));
        if (index < 0 || index >= shape[j])
          throw Error(t + " の添字が範囲外です");
        k = k * shape[j] + index;
      });
      return len ? shape[args.length] : values[k];
    };
  }
  function parse(min: number): Expr {
    let left = atom();
    while (
      Object.hasOwn(precedence, tokens[i]) &&
      precedence[tokens[i]] >= min
    ) {
      const op = tokens[i++];
      left = combine(op, left, parse(precedence[op] + 1));
    }
    return left;
  }
  const expr = parse(1);
  if (i !== tokens.length) throw Error("式を確認してください　" + tokens[i]);
  return expr;
}
export const changedPrefix = "変化 ";
