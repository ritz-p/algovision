// Keep comments, strings, and unrelated declarations out of source edits.
// Unsupported forms fail closed so editing cannot erase a computed expression.
export function literal(source: string, name: string, matrix = false) {
  if (!/^[a-zA-Z_]\w*$/.test(name)) throw Error("入力変数名を確認してください");
  const mask = source.replace(
    /\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"/g,
    (m) => " ".repeat(m.length),
  );
  if (/\br#*"|\/\*/.test(mask) || /\br#*"/.test(source))
    throw Error("特殊な文字列やコメントを含むコードには対応していません");
  const main = /\bfn\s+main\s*\(\s*\)\s*\{/.exec(mask);
  if (!main) throw Error("fn main() が必要です");
  const offset = main.index + main[0].length;
  let end = offset,
    level = 1;
  for (; end < mask.length && level; end++) {
    if (mask[end] === "{") level++;
    if (mask[end] === "}") level--;
  }
  const body = mask.slice(offset, end);
  const matches = [
    ...body.matchAll(new RegExp("\\blet\\s+(?:mut\\s+)?" + name + "\\b", "g")),
  ];
  if (matches.length !== 1)
    throw Error("main で " + name + " を一度だけ宣言してください");
  const index = offset + matches[0].index! + matches[0][0].length;
  const prefix = /^\s*(?::[^=;]+)?=\s*(?:vec\s*!\s*)?/.exec(mask.slice(index));
  const start = index + (prefix?.[0].length ?? 0);
  const stop = mask.indexOf(";", start);
  const raw = source.slice(start, stop).trimEnd();
  const row = String.raw`\[\s*(?:-?\d+\s*(?:,\s*-?\d+\s*)*,?\s*)?\]`;
  const pattern = matrix
    ? "\\[\\s*" + row + "(?:\\s*,\\s*" + row + ")*\\s*,?\\s*\\]"
    : row;
  if (!prefix || stop < 0 || !new RegExp("^" + pattern + "$").test(raw))
    throw Error(name + " の初期値には整数を列挙した配列を使ってください");
  return {
    start,
    end: start + raw.length,
    raw,
    replace: (value: string) =>
      source.slice(0, start) + value + source.slice(start + raw.length),
  };
}
