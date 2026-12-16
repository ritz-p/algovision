import { it, expect } from "vitest";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { changes, searchChanges, heatCounts } from "../src/editor/changes";
import { dpTables, dpRoute } from "../src/editor/traceMaps";
import { searchPath } from "../src/editor/searchPath";
import { inputGraph } from "../src/editor/inputGraph";
import { workExamples } from "../src/editor/workExamples";
import { randomTest } from "../src/editor/randomTest";
function trace(source, stdin = "") {
  const data = JSON.parse(
    execFileSync(
      "cargo",
      ["run", "-q", "-p", "rust-engine", "--example", "trace", "--", "--input"],
      { input: JSON.stringify([source, stdin]), maxBuffer: 8 * 1024 * 1024 },
    ),
  );
  expect(data.Err?.message).toBeUndefined();
  return data.Ok;
}
it("照合用の input! で三次元配列と重み付き辺を続けて読める", () => {
  const source = `use proconio::{input, marker::Usize1};
fn main() {
    input! { n: usize, cube: [[[usize; 2]; 2]; n] }
    input! { m: usize, edges: [(Usize1, Usize1, i64); m] }
    let (u, v, w) = edges[0];
    println!("{} {} {} {}", cube[0][1][0], u, v, w);
}`;
  const input = "1 1 2 3 4 1 1 2 8";
  const dir = mkdtempSync(join(tmpdir(), "algovision-compat-"));
  try {
    const exe = join(dir, process.platform === "win32" ? "read.exe" : "read");
    const library = join(dir, "libproconio.rlib");
    execFileSync("rustc", [
      "--edition=2018",
      "--crate-type=rlib",
      "--crate-name=proconio",
      "src-tauri/vendor/proconio/src/lib.rs",
      "-o",
      library,
    ]);
    execFileSync(
      "rustc",
      ["--edition=2021", "--extern", "proconio=" + library, "-", "-o", exe],
      {
        input: source,
      },
    );
    const actual = execFileSync(exe, { input, encoding: "utf8" }).trim();
    expect(actual).toBe("3 0 1 8");
    expect(trace(source, input).find((e) => e.kind === "Output").text).toBe(
      actual,
    );
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}, 30000);
it("添字とスコープを区別して書き込みを数える", () => {
  const e = trace(
    "fn main(){let mut dp=[[0,0],[0,0]];dp[1][0]=5;{let mut dp=[0,1];dp.swap(0,1);}dp[1][0]+=1;}",
  );
  const log = changes(e),
    a = searchChanges(log, "dp[1][0]");
  expect(a).toHaveLength(2);
  expect(searchChanges(log, "dp[0]")).toHaveLength(1);
  expect(heatCounts(log, a[0].binding, 4, a[0].step)).toEqual([0, 0, 1, 0]);
  expect(heatCounts(log, a[0].binding, 4, e.length)).toEqual([0, 0, 2, 0]);
});
it("min / max が実際に選択したセルをたどり、上書きの影響を受けない", () => {
  for (const op of ["min", "max"]) {
    const e = trace(
      "fn main(){let mut dp=[[1,5],[2,0]];dp[1][1]=dp[0][1]." +
        op +
        "(dp[1][0])+1;dp[0][1]=100;}",
    );
    const table = dpTables(e)[0],
      c = table.changes[0];
    expect(c.sources).toHaveLength(2);
    expect(dpRoute(e, table, c)).toEqual([op === "min" ? 2 : 1, 3]);
  }
});
it("合算の DP で単一の経路を捏造しない", () => {
  const e = trace(
    "fn main(){let mut dp=[1;5];for i in 2..5{dp[i]=dp[i-1]+dp[i-2];}}",
  );
  const table = dpTables(e)[0];
  expect(dpRoute(e, table, table.changes.at(-1))).toHaveLength(1);
});
it("更新先の旧値を含む加算では単一の採用経路を表示しない", () => {
  const events = trace(
    "fn main(){let mut dp=[1;3];for i in 1..3{dp[i]=dp[i]+dp[i-1];}}",
  );
  const table = dpTables(events)[0];
  const last = table.changes.at(-1);
  expect(last.chosen).toBeUndefined();
  expect(last.sources.map((s) => s.index)).toEqual([2, 1]);
  expect(dpRoute(events, table, last)).toEqual([2]);
});
it("加算代入は更新先の旧値も使い、定数を加える遷移だけが一意になる", () => {
  for (const [update, expected] of [
    ["dp[i]+=dp[i-1]", [2]],
    ["dp[i]=dp[i-1]+1", [0, 1, 2]],
  ]) {
    const events = trace(
      `fn main(){let mut dp=[1;3];for i in 1..3{${update};}}`,
    );
    const table = dpTables(events)[0];
    expect(dpRoute(events, table, table.changes.at(-1))).toEqual(expected);
  }
});
it.each(workExamples.slice(0, 3))(
  "$title の探索順を実際の出力・更新と照合",
  ({ source, stdin, title }) => {
    const e = trace(source, stdin),
      g = inputGraph(stdin);
    const at = (step) => searchPath(e, g, step, 0, false, g.n - 1);
    const end = at(e.length);
    expect(at(0).order).toHaveLength(0);
    if (title.includes("Dijkstra")) {
      expect(end.order).toEqual([0, 2, 1, 3, 4]);
      expect(end.path).toEqual([0, 2, 1, 3, 4]);
      expect(end.distance.get(4)).toBe(7);
    } else {
      expect(end.order).toEqual(
        e.filter((x) => x.kind === "Output").map((x) => Number(x.text) - 1),
      );
      expect(end.path[0]).toBe(0);
      expect(end.path.at(-1)).toBe(6);
    }
  },
);
it("別の関数や内側の dist を抜けると元の距離と経路に戻る", () => {
  const g = inputGraph("3 3\n0 1 1\n0 2 2\n1 2 10\n");
  const events = trace(`fn helper(){
    let mut dist=[0,7,99]; dist[2]=dist[1]+1;
  }
  fn main(){
    let mut dist=[0,99,99];
    dist[1]=dist[0]+1; dist[2]=dist[0]+2;
    helper();
    {let mut dist=[0,4,99];dist[2]=dist[1]+1;}
    {dist[2]=dist[1]+10;}
  }`);
  const at = (step) => searchPath(events, g, step, 0, false, 2);
  const writes = events.filter((e) => e.kind === "ArrayWrite" && e.index === 2);
  const returned = events.find((e) => e.kind === "FunctionReturned");
  const exited = events.find(
    (e) => e.kind === "ScopeExited" && e.step > writes[2].step,
  );
  for (const step of [returned.step, exited.step]) {
    expect(at(step).distance.get(2)).toBe(2);
    expect(at(step).path).toEqual([0, 2]);
  }
  for (const [i, expected] of [
    [1, 8],
    [2, 5],
  ]) {
    expect(at(writes[i].step).distance.get(2)).toBe(expected);
    expect(at(writes[i].step).path).toEqual([1, 2]);
  }
  expect(at(events.length).path).toEqual([0, 1, 2]);
  expect(at(events.length).distance.get(2)).toBe(11);
});
it("借用した距離配列への書き込みは引数名が違っても呼び出し元に反映する", () => {
  const g = inputGraph("3 3\n0 1 1\n0 2 2\n1 2 10\n");
  const events = trace(`fn relax(d:&mut [i32]) { d[2]=d[1]+10; }
  fn main(){
    let mut dist=[0,99,99];
    dist[1]=dist[0]+1;
    relax(&mut dist);
  }`);
  const end = searchPath(events, g, events.length, 0, false, 2);
  expect(end.distance.get(2)).toBe(11);
  expect(end.path).toEqual([0, 1, 2]);
});
it("距離を改善しない min では直前の親を保ち、改善した時点だけ経路を更新する", () => {
  const g = inputGraph("3 3\n0 1 1\n0 2 2\n1 2 10\n");
  const events = trace(`fn main(){
    let mut dist=[0,99,99];
    let weight=[[0,1,2],[1,0,10],[2,10,0]];
    dist[1]=dist[0]+weight[0][1];
    dist[2]=dist[0]+weight[0][2];
    dist[2]=dist[2].min(dist[1]+weight[1][2]);
    dist[1]=dist[1].min(dist[2]+weight[2][1]);
    dist[2]=dist[2].min(dist[1]+1);
    dist[2]=dist[2].min(dist[1]+0);
  }`);
  const writes = events.filter(
    (e) => e.kind === "ArrayWrite" && e.name === "dist",
  );
  const at = (i) => searchPath(events, g, writes[i].step, 0, false, 2);
  for (const i of [1, 2, 3, 4]) {
    expect(at(i).distance.get(2)).toBe(2);
    expect(at(i).path).toEqual([0, 2]);
  }
  expect(at(5).distance.get(2)).toBe(1);
  expect(at(5).path).toEqual([0, 1, 2]);
  expect(at(2).path).toEqual([0, 2]);
});
it("初回の据え置きや複数候補の合算では親を推定せず、明示した採用元をたどる", () => {
  const g = inputGraph("3 3\n0 1 1\n0 2 2\n1 2 10\n");
  const events = trace(`fn main(){
    let mut dist=[3,1,2];
    dist[2]=dist[2].min(dist[0]+1);
    dist[2]=dist[0].min(dist[1]);
    dist[2]=dist[0]+dist[1];
  }`);
  const paths = events
    .filter((e) => e.kind === "ArrayWrite")
    .map((e) => searchPath(events, g, e.step, 0, false, 2).path);
  expect(paths).toEqual([[2], [1, 2], [2]]);
});
it("再現可能なシードで最初の WA を検出し元と縮小結果を返す", async () => {
  const run = async (src, stdin) => ({
    Ok: [
      {
        kind: "Output",
        text:
          src === "ref"
            ? "0"
            : String(Number(stdin.trim().split(/\s+/).length > 1)),
      },
    ],
  });
  const args = ["main", { reference: "ref" }, "array", 8, 13, 1, 20];
  const check = () =>
    randomTest(
      ...args,
      () => true,
      () => {},
      run,
    );
  const r = await check();
  expect(r.trials.length).toBe(2);
  expect(r.trials[0].item.name).toContain("#13");
  expect(r.trials[1].item.stdin.length).toBeLessThan(
    r.trials[0].item.stdin.length,
  );
  expect(await check()).toEqual(r);
  expect(
    await randomTest(
      ...args,
      () => false,
      () => {},
      run,
    ),
  ).toBeUndefined();
  const failed = await randomTest(
    ...args,
    () => true,
    () => {},
    async () => ({ Err: { line: 1, message: "RE" } }),
  );
  expect(failed.trials).toHaveLength(1);
  expect(failed.trials[0].answer.status).toBe("RE");
});
