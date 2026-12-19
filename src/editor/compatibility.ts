import type { Diagnostic, Event } from "../playback/types";

export type LocalSource = {
  path: string;
  size: number;
  read: () => Promise<string>;
};
export type CompatibilityRow = {
  file: string;
  status: string;
  reason?: string;
  line?: number;
  digest: string;
  hasInput?: boolean;
  previous?: string;
};
export type Report = { date: string; rows: CompatibilityRow[] };
type Evaluator = (
  source: string,
  stdin: string,
) => Promise<{ Ok: Event[] } | { Err: Diagnostic }>;

export function candidates(files: LocalSource[]) {
  return files
    .filter(
      (f) =>
        /\.rs$/i.test(f.path) &&
        !/(^|\/)(target|node_modules|\.git|\.cargo)\//.test(f.path),
    )
    .sort((a, b) => a.path.localeCompare(b.path));
}
export function classify(message: string) {
  if (/未対応|のみ使用できます|サポートしていません/.test(message))
    return "未対応";
  if (/上限|までです|KiB|範囲超過|制限/.test(message)) return "上限";
  if (/標準入力|入力が不足|読み取り|入力が必要/.test(message))
    return "入力要確認";
  if (/構文エラー/.test(message)) return "構文エラー";
  return "実行エラー";
}
export function summary(rows: CompatibilityRow[]) {
  const groups = new Map<string, number>();
  for (const r of rows) groups.set(r.status, (groups.get(r.status) ?? 0) + 1);
  const total = rows.length - (groups.get("空のひな形") ?? 0);
  const supplied = rows.filter((r) => r.hasInput && r.status !== "空のひな形");
  const verified = supplied.filter((r) =>
    ["完走", "出力一致", "出力差"].includes(r.status),
  ).length;
  const completed =
    (groups.get("完走") ?? 0) +
    (groups.get("出力一致") ?? 0) +
    (groups.get("出力差") ?? 0);
  return {
    withInput: supplied.length,
    inputCompleted: verified,
    groups: [...groups].sort((a, b) => b[1] - a[1]),
    total,
    completed,
    rate: total ? ((completed * 100) / total).toFixed(1) + "%" : "—",
  };
}
export function differences(report: Report, old?: Report) {
  const prior = new Map(old?.rows.map((r) => [r.file, r]));
  return report.rows.map((r) => {
    const p = prior.get(r.file);
    return {
      ...r,
      previous: p && p.digest === r.digest && r.digest ? p.status : undefined,
    };
  });
}
export async function scan(
  files: LocalSource[],
  run: Evaluator,
  progress: (done: number, total: number) => void = () => {},
  alive = () => true,
): Promise<Report> {
  const all = new Map(files.map((f) => [f.path, f]));
  const unique = [...all.values()];
  const plans = candidates(unique).flatMap((f) => {
    const stem = f.path.slice(0, -3);
    const prefix = stem + ".cases/";
    const paired = unique
      .filter((x) => x.path.startsWith(prefix) && x.path.endsWith(".in"))
      .map((x) => ({
        f,
        base: x.path.slice(0, -3),
        label: f.path + " #" + x.path.slice(prefix.length, -3),
      }));
    return paired.length && !all.has(stem + ".in") && !all.has(stem + ".out")
      ? paired
      : [{ f, base: stem, label: f.path }, ...paired];
  });
  const sources = plans,
    rows: CompatibilityRow[] = [];
  if (!sources.length) throw Error("Rust ファイルが見つかりません");
  const encoder = new TextEncoder();
  const read = async (f?: LocalSource) => {
    if (!f) return "";
    if (f.size > 32768) throw Error("32 KiB 超");
    return (await f.read()).replace(/^\uFEFF/, "");
  };
  progress(0, sources.length);
  for (const { f, base: stem, label } of sources) {
    if (!alive()) throw Error("測定を中止しました");
    const row: CompatibilityRow = { file: label, status: "", digest: "" };
    try {
      const [source, input, expected] = await Promise.all([
        read(f),
        read(all.get(stem + ".in")),
        read(all.get(stem + ".out")),
      ]);
      row.hasInput = all.has(stem + ".in");
      const check = all.has(stem + ".out");
      const hash = await crypto.subtle.digest(
        "SHA-256",
        encoder.encode(
          JSON.stringify([
            source,
            row.hasInput ? input : null,
            check ? expected : null,
          ]),
        ),
      );
      row.digest = Array.from(new Uint8Array(hash), (n) =>
        n.toString(16).padStart(2, "0"),
      ).join("");
      if (
        /^\s*(?:use\s+[^;]+;\s*)*fn\s+main\s*\(\s*\)\s*\{\s*(?:input!\s*\{\s*\}\s*;?\s*)?\}\s*$/.test(
          source,
        ) ||
        !source.trim()
      ) {
        row.status = "空のひな形";
      } else {
        if (!alive()) throw Error("中止");
        const result = await run(source, input);
        if ("Err" in result) {
          const e = result.Err;
          row.status = classify(e.message);
          row.line = e.line;
          // Keep diagnostic categories, never raw input tokens or source text.
          if (row.status === "未対応") {
            const line = source.split("\n")[e.line - 1] ?? "";
            const imported = /^\s*use\s+([a-zA-Z_]\w*)/.exec(line);
            const method = /\.\s*([a-zA-Z_]\w*)\s*\(/.exec(
              line.slice(Math.max(0, e.column - 1)),
            );
            row.reason = imported
              ? "use " + imported[1]
              : method
                ? "." + method[1] + "()"
                : e.message.split(/[「　：]/)[0].slice(0, 90);
          }
        } else if (check) {
          const output = result.Ok.flatMap((e) =>
            e.kind === "Output"
              ? [e.text + (e.layout === "inline" ? "" : "\n")]
              : [],
          )
            .join("")
            .replace(/\r\n?/g, "\n")
            .replace(/\n$/, "");
          row.status =
            output === expected.replace(/\r\n?/g, "\n").replace(/\n$/, "")
              ? "出力一致"
              : "出力差";
        } else row.status = "完走";
      }
    } catch (e) {
      row.status = String(e).includes("KiB") ? "上限" : "検査失敗";
    }
    if (!alive()) throw Error("測定を中止しました");
    rows.push(row);
    progress(rows.length, sources.length);
  }
  return { rows, date: new Date().toISOString() };
}
