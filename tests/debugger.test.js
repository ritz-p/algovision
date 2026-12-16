import { it, expect, vi } from "vitest";
import { execFileSync } from "node:child_process";
import { samples } from "../src/samples";
import { History, apply, initial } from "../src/playback/history";
import { infer } from "../src/visualization/infer";
import { causalPath } from "../src/playback/path";
import { minimize, counterexample } from "../src/comparison/search";
import { versions } from "../src/visualization/Details";
import { plotWindow } from "../src/visualization/window";

const source = (id) => samples.find((s) => s.file === id + ".rs").source;
function recorded(input) {
  return JSON.parse(
    execFileSync(
      "cargo",
      [
        "run",
        "-q",
        "-p",
        "rust-engine",
        "--example",
        "trace",
        "--",
        "--recorded",
      ],
      { input, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
    ),
  );
}
function run(input) {
  const data = recorded(input);
  if (data.Err) throw Error(data.Err.message);
  const h = new History(data.Ok);
  const vars = h.at(data.Ok.length).vars;
  return {
    h,
    get: (k) => vars.find((v) => v.name === k)?.value,
    output: data.Ok.findLast((e) => e.kind === "Output")?.text,
  };
}
it("12 例で実行結果と専用表示を確認", () => {
  const expected = {
    condense: "縮約 [[0, 1, 0], [0, 0, 1], [0, 0, 0]]",
    twosat: "充足 [1, 0, 1]",
    lcp: "SA [5, 3, 1, 0, 4, 2] LCP [0, 1, 3, 0, 0, 2]",
    jumpdp: "最小費用 38 逆順 [5, 3, 1, 0]",
    sos: "部分集合和 [2, 3, 6, 7, 5, 7, 11, 18]",
    cht: "費用 [0, 10, 15, 37, 47, 89, 96]",
    divide_dp: "最小費用 99",
    egcd: "最大公約数 2 係数 -9 47",
    miller: "素数 false",
    rho: "因子 97",
    ntt: "変換 [10, 16, 6, 11, 15, 13, 7, 15]",
    linkcut: "根 [0, 2, 0]",
  };
  for (const [id, want] of Object.entries(expected)) {
    const src = source(id),
      r = run(src);
    expect(r.output, id).toBe(want);
    expect(infer(src, r.h.events).primary.fields.atlas).toBe(id);
  }
}, 60000);
it("境界条件、経路復元、素数、矛盾、NTT を照合", () => {
  expect(
    run(source("twosat").replace("[[0,2],[1,4],[3,5],[0,5]]", "[[0,0],[1,1]]"))
      .output,
  ).toBe("充足不能");
  expect(run(source("jumpdp").replace("10,30,40,20,25,12", "7")).output).toBe(
    "最小費用 0 逆順 [0]",
  );
  expect(run(source("miller").replace("561", "97")).output).toBe("素数 true");
  const input = [2, 7, 5, 3, 2, 1, 6, 4];
  const ntt = run(source("ntt").replace("1,2,3,4,0,0,0,0", input.join(",")));
  expect(ntt.get("a")).toEqual(
    input.map(
      (_, k) =>
        input.reduce(
          (s, v, i) => s + v * Number(9n ** BigInt(k * i) % 17n),
          0,
        ) % 17,
    ),
  );
  const x = [0, 1, 7, 10, 11],
    dp = [0];
  for (let i = 1; i < x.length; i++)
    dp.push(Math.min(...dp.map((v, j) => v + (x[i] - x[j]) ** 2 + 6)));
  expect(
    run(source("cht").replace("0,2,3,7,9,15,16", x.join(","))).get("dp"),
  ).toEqual(dp);
}, 30000);
it("同じループを別の記述で書いたときの最大値・最小値更新を判定", () => {
  const max =
    "fn main(){let a=[4,1,7,9];let mut best=a[0];for i in 1..4{let v=a[i];if v>best{best=v;}}}";
  const min =
    "fn main(){let z=[9,3,6,1];let mut x=z[0];let mut k=1;while k<4{if x>z[k]{x=z[k];}k+=1;}}";
  const detect = (s) => infer(s, run(s).h.events).primary?.fields.method;
  expect(detect(max)).toBe("maxScan");
  expect(detect(min)).toBe("minScan");
  expect(detect(max.replace("best=v;", "best=42;"))).not.toBe("maxScan");
});
it("エラー前の未完の呼び出しもシークできる", () => {
  const { Err } = recorded(
    "fn divide(x:i32)->i32 { 8/x } fn main(){let a=[0,2];let v=divide(a[0]);}",
  );
  const h = new History(Err.history);
  expect(h.at(h.events.length).calls[0].entry.function).toBe("divide");
  expect(h.at(0).vars).toEqual([]);
  expect(h.events.some((e) => e.kind === "ExecutionFinished")).toBe(false);
  const { h: jump } = run(source("jumpdp"));
  const origin = jump.at(jump.events.length).vars.find((v) => v.name === "dp")
    .cells[5];
  const path = causalPath(jump, [origin]);
  expect(
    path.points.some((n) => jump.events[n - 1].kind === "ConditionEvaluated"),
  ).toBe(true);
});
it("履歴の各区間の出力、宣言、配列の状態が一致し、保持する中間状態は17個以内", () => {
  const { h } = run(
    'fn main(){let mut a=[0;256];for i in 0..2400{a[i%256]=i;if i%30==0{println!("{}",i);}}}',
  );
  const state = initial(),
    saved = [];
  for (const e of h.events) {
    apply(state, e);
    if (e.step % 457 === 0) saved.push([e.step, structuredClone(state)]);
  }
  for (const [step, s] of saved.reverse()) expect(h.at(step)).toEqual(s);
  expect(h.checkpointCount).toBeLessThanOrEqual(17);
  expect(plotWindow(1024, 0, 660, 44)).toEqual([0, 25]);
  expect(plotWindow(1024, 45000, 660, 44)[1]).toBe(1024);
  expect(plotWindow(1024, 0, 660, 44, true)).toEqual([0, 1024]);
}, 15000);
it("版ごとの葉は共有した子も辿る", () => {
  const { get } = run(source("persistent"));
  const rows = get("roots").map((i) =>
    versions(i, get("sum"), get("left"), get("right")),
  );
  expect(rows).toEqual([
    [0, 0, 0, 0],
    [0, 5, 0, 0],
    [0, 5, 0, 7],
    [0, 3, 0, 7],
  ]);
});
it("比較の反例を再現し、失敗し続ける場合だけ縮小", async () => {
  const fails = async (a) => a.includes(3) && a.includes(5);
  expect(await minimize([1, 3, 4, 5, 6], fails)).toEqual([3, 5]);
  const run = async (a) => [
    { resultValue: a },
    { resultValue: a.slice().reverse() },
  ];
  const search = () => counterexample(42, run, () => {});
  const r = await search();
  expect(r).toEqual(await search());
  expect(r.tiny.length).toBe(2);
  expect(
    await counterexample(
      8,
      async (a) => [{ resultValue: a }, { resultValue: a }],
      () => {},
    ),
  ).toBeUndefined();
});
it("不正な保存設定を無視する", async () => {
  vi.stubGlobal("localStorage", {});
  try {
    const { decode } = await import("../src/studio/Board");
    expect(decode("null").tiles).toEqual([]);
    const t = {
      cols: 2,
      tiles: [{ name: "a", mode: "bars", label: "A", color: "#881122" }],
    };
    expect(decode(JSON.stringify(t))).toEqual(t);
    t.tiles[0].color = "url(bad)";
    expect(decode(JSON.stringify(t)).tiles).toEqual([]);
  } finally {
    vi.unstubAllGlobals();
  }
});
it("swap と一時変数による配列反転を区別せず検出する", () => {
  const detect = (body) => {
    const src =
      "fn main(){let mut a=[1,2,3,4,5,6];for i in 0..3{let j=5-i;" +
      body +
      "}}";
    return infer(src, run(src).h.events).primary?.fields.method;
  };
  expect(detect("a.swap(i,j);")).toBe("reverse");
  expect(detect("let old=a[i];a[i]=a[j];a[j]=old;")).toBe("reverse");
  expect(detect("a[i]=a[j];a[j]=a[i];")).not.toBe("reverse");
});
it("各反復で作り直した best は累積最大値ではない", () => {
  const src =
    "fn main(){let a=[9,7,4]; for i in 0..3 { let mut best=0; if a[i]>best { best=a[i]; } }}";
  expect(infer(src, run(src).h.events).primary?.fields.method).not.toBe(
    "maxScan",
  );
});
it("部分履歴の再生は実行前に設定した条件で停止する", async () => {
  vi.stubGlobal("localStorage", {});
  vi.resetModules();
  const src = "fn main(){let mut x=1;x=7;let fail=1/0;}";
  const result = recorded(src);
  vi.doMock("../src/engine", () => ({
    execute: async () => result,
    cancel: () => {},
  }));
  try {
    const { useSession: s } = await import("../src/store");
    s.setState({ source: src, sample: 0, rules: ["x == 7"], speed: 0 });
    await s.getState().run();
    const last = s.getState().step;
    s.getState().toggle();
    s.getState().tick();
    expect(s.getState().step).toBeLessThan(last);
    expect(s.getState().history.events[s.getState().step - 1].value).toBe(7);
  } finally {
    vi.doUnmock("../src/engine");
    vi.unstubAllGlobals();
    vi.resetModules();
  }
});
it("内外の配列の交換を合算しない", () => {
  const src =
    "fn main(){let mut a=[1,2,3,4];{let mut a=[5,6,7,8];a.swap(0,3);}a.swap(1,2);}";
  const blocks = src.replace(";{let", ";if true {let");
  const spec = (text) => infer(text, run(text).h.events).primary?.fields.method;
  expect(spec(blocks)).not.toBe("reverse");
  expect(spec(blocks.replace(";if true", ";a.swap(0,3);if true"))).toBe(
    "reverse",
  );
});
it("再帰の内外で同名配列の部分交換を合算せず、復帰後は呼び出し元を追跡する", () => {
  const method = (body) => {
    const src = `fn f(n:i32){let mut a=[1,2,3,4];${body}} fn main(){f(1);}`;
    return infer(src, run(src).h.events).frames.get("f").primary?.fields.method;
  };
  expect(method("if n==0{a.swap(0,3);}else{f(n-1);a.swap(1,2);}")).not.toBe(
    "reverse",
  );
  expect(method("if n>0{a.swap(0,3);f(n-1);a.swap(1,2);}")).toBe("reverse");
  expect(
    method("if n>0{let t=a[0];a[0]=a[3];f(n-1);a[3]=t;a.swap(1,2);}"),
  ).toBe("reverse");
});
