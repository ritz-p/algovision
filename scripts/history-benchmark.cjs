// Run from the repository root with Playwright available to Node.
const { chromium } = require("playwright");
const { buildSync } = require("esbuild");
const { execFileSync } = require("node:child_process");
const trace = JSON.parse(
  execFileSync(
    "cargo",
    ["run", "-q", "--locked", "-p", "rust-engine", "--example", "trace"],
    {
      input: "fn main(){let mut a=[0;1024];for i in 0..8000{a[i%1024]=i;}}",
      maxBuffer: 32 * 1024 * 1024,
    },
  ),
);
(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    for (const dir of process.argv.slice(2)) {
      const code = buildSync({
        entryPoints: [dir + "/src/playback/history.ts"],
        bundle: true,
        write: false,
        globalName: "benchHistory",
      }).outputFiles[0].text;
      const page = await browser.newPage();
      await page.setContent('<canvas width="1024" height="220"></canvas>');
      await page.addScriptTag({ content: code });
      const cdp = await page.context().newCDPSession(page);
      const used = async () => {
        await cdp.send("HeapProfiler.collectGarbage");
        return (await cdp.send("Runtime.getHeapUsage")).usedSize;
      };
      await page.evaluate((events) => {
        window.traceEvents = events;
      }, trace);
      const before = await used();
      const stats = await page.evaluate(async () => {
        const ctx = document.querySelector("canvas").getContext("2d");
        const h = (window.timeline = new benchHistory.History(
          window.traceEvents,
        ));
        const n = h.events.length;
        let sum = 0,
          first;
        const frame = () =>
          new Promise((resolve) => requestAnimationFrame(resolve));
        h.at(n);
        let elapsed = 0;
        for (let f = 0; f < 96; f++) {
          const timestamp = await frame();
          first ??= timestamp;
          const start = performance.now();
          let a;
          for (let j = 0; j < 12; j++) a = h.at(n - (f * 12 + j)).vars[0].value;
          elapsed += performance.now() - start;
          ctx.clearRect(0, 0, 1024, 220);
          a.forEach((v, i) => {
            sum += v;
            ctx.fillRect(i, 220 - (v % 220), 1, v % 220);
          });
        }
        return {
          n,
          sum,
          seekMs: elapsed,
          fps: 96000 / ((await frame()) - first),
          replays: h.replayedEvents,
          states: h.checkpointCount,
        };
      });
      console.log(dir, { ...stats, heapBytes: (await used()) - before });
      await page.close();
    }
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
