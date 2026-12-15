import { literal } from "../editor/literals";

export type Field = {
  name: string;
  matrix: boolean;
  data: number[][];
  start: number;
  end: number;
};
export function inputs(source: string) {
  const fields: Field[] = [];
  const seen = new Set<string>();
  for (const match of source.matchAll(
    /\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=\s*(?:vec\s*!\s*)?\[\s*(\[)?/g,
  )) {
    const name = match[1],
      matrix = !!match[2];
    if (seen.has(name)) continue;
    try {
      const { raw, start, end } = literal(source, name, matrix);
      const values = JSON.parse(raw.replace(/,\s*\]/g, "]"));
      seen.add(name);
      fields.push({
        name,
        matrix,
        data: matrix ? values : [values],
        start,
        end,
      });
    } catch {
      /* skip expressions, repetitions and ambiguous targets */
    }
  }
  return fields;
}
export type InputKind = "配列" | "行列" | "木" | "文字列";
export function initialKind(field: Field): InputKind {
  return field.matrix
    ? "行列"
    : ["parent", "tree"].includes(field.name)
      ? "木"
      : ["text", "pattern"].includes(field.name) &&
          field.data[0].every(
            (n) =>
              n >= 0 &&
              (n < 26 ||
                (n >= 32 &&
                  n <= 1114111 &&
                  !(n >= 65 && n <= 90) &&
                  !(n >= 55296 && n <= 57343))),
          )
        ? "文字列"
        : "配列";
}
export function chars(row: number[]) {
  return row
    .map((n) =>
      n >= 0 && n < 26
        ? String.fromCharCode(65 + n)
        : n >= 32 && n <= 1114111
          ? String.fromCodePoint(n)
          : "�",
    )
    .join("");
}
export function parseField(f: Field, value: string, mode: InputKind) {
  if (mode === "文字列") {
    if (!value || Array.from(value).length > 1024)
      throw Error("1 ～ 1,024 文字で入力してください");
    return [
      Array.from(value, (c) =>
        /^[A-Z]$/.test(c) ? c.charCodeAt(0) - 65 : c.codePointAt(0)!,
      ),
    ];
  }
  const rows = value
    .trim()
    .split(/\r?\n/)
    .map((line) =>
      line
        .trim()
        .split(/[,、\s]+/)
        .map((s) => {
          if (!/^-?\d+$/.test(s) || !Number.isSafeInteger(Number(s)))
            throw Error("整数を空白またはカンマで区切ってください");
          return Number(s);
        }),
    );
  if (
    rows.some((r) => r.length !== rows[0].length) ||
    (!f.matrix && rows.length !== 1)
  )
    throw Error("行と列の数を確認してください");
  if (rows.length * rows[0].length > 1024)
    throw Error("合計 1,024 要素までです");
  if (mode === "木" && f.name === "parent") {
    if (
      rows[0][0] !== f.data[0][0] ||
      rows[0].some((x, i) => i > 0 && (x < 0 || x >= i))
    )
      throw Error(
        "根の親は " +
          f.data[0][0] +
          " に固定し、親は子より小さい番号にしてください",
      );
  }
  return rows;
}
export function patchInput(source: string, field: Field, data: number[][]) {
  const raw = field.matrix
    ? "[\n        " +
      data.map((r) => JSON.stringify(r)).join(",\n        ") +
      "\n    ]"
    : JSON.stringify(data[0]);
  return source.slice(0, field.start) + raw + source.slice(field.end);
}
