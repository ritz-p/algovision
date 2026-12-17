// Offline batch mode. No compiler, subprocess from the selected folder, or network.
import { readdir, readFile, stat, writeFile, rename } from "node:fs/promises";
import { resolve, join } from "node:path";
import { execFileSync } from "node:child_process";
import { scan, summary, differences } from "../src/editor/compatibility.ts";
const [folder, executable, out, fixtures] = process.argv.slice(2);
if (!folder || !executable || !out || !out.endsWith(".json"))
  throw Error("compat <folder> <algovision.exe> <report.json>");
async function files(dir, base = "") {
  const list = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (
      entry.isDirectory() &&
      ![".git", ".cargo", "node_modules", "target"].includes(entry.name)
    )
      list.push(...(await files(path, base + entry.name + "/")));
    if (entry.isFile() && /\.(rs|in|out)$/i.test(entry.name))
      list.push({
        path: base + entry.name,
        size: (await stat(path)).size,
        read: async () =>
          new TextDecoder("utf-8", { fatal: true }).decode(
            await readFile(path),
          ),
      });
  }
  return list;
}
if (!(await stat(resolve(executable))).isFile())
  throw Error("実行器がありません");
let prior;
try {
  prior = JSON.parse(await readFile(out, "utf8"));
  if (prior.format !== "algovision-compat-v1")
    throw Error("既存の別形式のファイルは上書きできません");
} catch (e) {
  if (e.code !== "ENOENT") throw e;
}
const corpus = await files(resolve(folder));
if (fixtures)
  corpus.push(
    ...(await files(resolve(fixtures))).filter((f) =>
      /\.(in|out)$/.test(f.path),
    ),
  );
const report = await scan(corpus, async (source, stdin) =>
  JSON.parse(
    execFileSync(resolve(executable), ["--interpret-input"], {
      input: JSON.stringify([source, stdin]),
      windowsHide: true,
      timeout: 6000,
      maxBuffer: 32 * 1024 * 1024,
    }),
  ),
);
const stats = summary(report.rows);
report.rows = differences(report, prior?.last);
const history = [
  ...(prior?.history ?? []),
  { date: report.date, ...stats },
].slice(-20);
const tmp = out + "." + process.pid + ".tmp";
await writeFile(
  tmp,
  JSON.stringify(
    { format: "algovision-compat-v1", history, last: report },
    null,
    2,
  ),
  { flag: "wx" },
);
await rename(tmp, out);
console.log(
  stats,
  "前回と差",
  report.rows.filter((r) => r.previous && r.previous !== r.status).length,
);
if (report.rows.some((r) => r.status === "検査失敗")) process.exitCode = 1;
