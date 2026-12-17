// Preserve UTF-16 offsets for Monaco markers, including after non-BMP text.
export function rustCode(source: string) {
  const chars = source.split("");
  let i = 0;
  function mask(n: number) {
    while (i < n) {
      if (chars[i] !== "\n") chars[i] = " ";
      i++;
    }
  }
  while (i < source.length) {
    if (source.startsWith("//", i)) {
      const end = source.indexOf("\n", i);
      mask(end < 0 ? source.length : end);
      continue;
    }
    if (source.startsWith("/*", i)) {
      let depth = 1;
      mask(i + 2);
      while (i < source.length && depth) {
        if (source.startsWith("/*", i)) {
          depth++;
          mask(i + 2);
        } else if (source.startsWith("*/", i)) {
          depth--;
          mask(i + 2);
        } else mask(i + 1);
      }
      continue;
    }
    if (chars[i] === "r") {
      const raw = /^r(#*)"/.exec(source.slice(i));
      if (raw) {
        const end = source.indexOf('"' + raw[1], i + raw[0].length);
        mask(end < 0 ? source.length : end + 1 + raw[1].length);
        continue;
      }
    }
    if (chars[i] === '"') {
      mask(i + 1);
      while (i < source.length) {
        if (chars[i] === '"') {
          mask(i + 1);
          break;
        }
        mask(Math.min(source.length, i + (chars[i] === "\\" ? 2 : 1)));
      }
      continue;
    }
    if (chars[i] === "'") {
      const c = /^'(?:\\.|[^'\\\n])'/u.exec(source.slice(i));
      if (c) {
        mask(i + c[0].length);
        continue;
      }
    }
    i++;
  }
  return chars.join("");
}
export function unsupported(source: string) {
  const code = rustCode(source);
  const warnings: { offset: number; length: number; message: string }[] = [];
  const rules: [RegExp, string][] = [
    [
      /\b(?:async|await|unsafe|trait|extern)\b/g,
      "この構文は Rust サブセットの対象外です",
    ],
    [/\b(?:f32|f64|i128|u128)\b/g, "この数値型には対応していません"],
    [
      /\b(?:todo|unimplemented|dbg|eprintln|format|print)\s*!/g,
      "未対応のマクロです。出力には println! を使えます",
    ],
    [
      /\.\s*(?:sort_by|sort_by_key|sort_unstable_by|sort_unstable_by_key)\s*(?=\()/g,
      "この標準メソッドは未対応です。昇順には sort() を使えます",
    ],
  ];
  for (const [pattern, message] of rules)
    for (const m of code.matchAll(pattern)) {
      warnings.push({ offset: m.index!, length: m[0].length, message });
      if (warnings.length === 64) return warnings;
    }
  return warnings;
}
export function bindings(source: string) {
  // input! declares its names in the surrounding Rust block.
  const code = rustCode(source).replace(/\binput\s*!\s*\{([^{}]*)\}/g, "$1");
  const scopes = [new Map<string, string>()];
  for (const m of code.matchAll(
    /[{}]|\blet\s+(?:mut\s+)?([a-zA-Z_]\w*)\s*(?::\s*([^=;\n]+))?\s*=\s*([^;{}\n]*)|(?:\bmut\s+)?\b([a-zA-Z_]\w*)\s*:\s*(?!:)(\[[^\]\n]+\]|(?:[iu](?:8|16|32|64|size)|bool|char|String|Chars|Bytes|Usize1)\b)/g,
  )) {
    if (m[0] === "{") {
      scopes.push(new Map());
      continue;
    }
    if (m[0] === "}") {
      if (scopes.length > 1) scopes.pop();
      continue;
    }
    const expr = m[3]?.trim() ?? "";
    const type =
      m[2]?.trim() ??
      m[5] ??
      /^-?[\d_]+([iu](?:8|16|32|64|size))$/.exec(expr)?.[1] ??
      (/^(true|false)$/.test(expr)
        ? "bool"
        : /^-?\d[\d_]*$/.test(expr)
          ? "整数"
          : /^vec!/.test(expr)
            ? "Vec<_>"
            : expr.startsWith("[")
              ? "配列"
              : "型未確定");
    scopes.at(-1)!.set(m[1] ?? m[4], type);
  }
  return new Map(scopes.flatMap((s) => Array.from(s)));
}
export const snippets = [
  [
    "input",
    "input! {\n    ${1:n}: usize,\n    ${2:a}: [i64; ${1:n}],\n}",
    "標準入力から配列を読む",
  ],
  ["println", 'println!("{}", ${1:ans});', "値を出力"],
  ["vec", "vec![${1:0}; ${2:n}]", "同じ値で初期化"],
  ["for", "for ${1:i} in 0..${2:n} {\n    $0\n}", "範囲を反復"],
  ["if", "if ${1:条件} {\n    $0\n}", "条件分岐"],
  ["main", "fn main() {\n    $0\n}", "エントリーポイント"],
];
