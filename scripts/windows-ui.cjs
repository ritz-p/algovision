// Exercise the packaged Tauri app, including its real Rust worker. The temporary
// WebView profile keeps test files and IndexedDB separate from user sessions.
const { chromium } = require("playwright-core");
const { spawn } = require("node:child_process");
const { mkdtemp, readdir, writeFile, mkdir } = require("node:fs/promises");
const { createServer } = require("node:net");
const { execFileSync } = require("node:child_process");
const { tmpdir } = require("node:os");
const { resolve, join } = require("node:path");
const assert = require("node:assert/strict");
const delay = (ms) => new Promise((done) => setTimeout(done, ms));

async function testPort() {
  const socket = createServer();
  await new Promise((resolve, reject) => {
    socket.once("error", reject);
    socket.listen(0, "127.0.0.1", resolve);
  });
  const port = socket.address().port;
  await new Promise((resolve) => socket.close(resolve));
  return port;
}

async function test() {
  if (process.platform !== "win32")
    throw Error("Windows with WebView2 is required");
  const dir = await mkdtemp(
    join(process.env.RUNNER_TEMP || tmpdir(), "algovision-ui-"),
  );
  const profile = join(dir, "profile");
  const exe = resolve(process.argv[2] || "target/release/algovision.exe");
  const port = await testPort();
  const endpoint = "http://127.0.0.1:" + port;
  const app = spawn(exe, [], {
    stdio: "inherit",
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: profile,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1 --disable-gpu`,
    },
  });
  let browser, page, launchError;
  app.on("error", (e) => {
    launchError = e;
  });
  try {
    for (let i = 0; i < 180; i++) {
      if (launchError) throw launchError;
      if (app.exitCode !== null)
        throw Error("Application exited: " + app.exitCode);
      const ready = await fetch(endpoint + "/json/version", {
        signal: AbortSignal.timeout(750),
      }).catch(() => undefined);
      if (ready?.ok) {
        await ready.json();
        browser = await chromium.connectOverCDP(endpoint, { timeout: 15000 });
        break;
      }
      await delay(200);
    }
    if (!browser) {
      console.error("Profile entries:", await readdir(profile).catch(() => []));
      if (process.env.GITHUB_ACTIONS === "true") {
        execFileSync(
          "powershell.exe",
          [
            "-NoProfile",
            "-Command",
            "Get-Process -Name algovision,msedgewebview2 -ErrorAction SilentlyContinue | Select-Object Name,Id,Responding,MainWindowTitle | Format-Table; Get-ChildItem target/release -File | Select-Object Name,Length; exit 0",
          ],
          { stdio: "inherit", windowsHide: true },
        );
      }
      throw Error("No WebView2 debugging endpoint on the test port");
    }
    const context = browser.contexts()[0];
    page =
      context.pages()[0] ??
      (await context.waitForEvent("page", { timeout: 15000 }));
    page.setDefaultTimeout(15000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    const button = (name) => page.getByRole("button", { name, exact: true });
    const field = (name) => page.getByLabel(name, { exact: true });
    await button("デバッグ").click();
    const source =
      'fn twice(x:i64)->i64 {\n    x*2\n}\nfn main(){\n    let a=3;\n    let b=twice(a);\n    println!("{b}");\n}';
    await page.locator(".files input[type=file]").setInputFiles({
      name: "example.rs",
      mimeType: "text/plain",
      buffer: Buffer.from(source),
    });
    await page
      .locator(".file-scroll .selected")
      .getByText("example.rs")
      .waitFor();
    await page.locator('button[title="最後に進む"]:enabled').waitFor();
    await page.locator('button[title="最後に進む"]').click();
    await page.locator('button[title="最初に戻る"]').click();
    await button("ステップイン").click();
    await button("ステップオーバー").click();
    await page
      .locator(".status")
      .getByText(/実行位置.*6 行目/)
      .waitFor();
    await button("値変更").click();
    await field("変更後の値").fill("8");
    await button("変更して再実行").click();
    await page.locator(".output-pair pre").nth(1).waitFor();
    assert.deepEqual(
      (await page.locator(".output-pair pre").allTextContents()).map((t) =>
        t.trim(),
      ),
      ["6", "16"],
    );
    await button("元の実行に戻る").click();
    await button("ステップイン").click();
    await page
      .locator(".status")
      .getByText(/実行位置.*2 行目/)
      .waitFor();
    await button("ステップアウト").click();
    await button("ステップオーバー").click();
    await page
      .locator(".status")
      .getByText(/実行位置.*7 行目/)
      .waitFor();
    console.log("step controls and altered execution passed");
    await button("テストケース").click();
    await field("新しい問題名").fill("test-42");
    await button("作成・切替").click();
    await page.waitForFunction(
      () =>
        document.querySelector('select[aria-label="保存先の問題"]')?.value ===
        "test-42",
    );
    await field("入出力ファイル").setInputFiles(
      [
        ["one.in", ""],
        ["one.out", "6"],
        ["two.in", ""],
        ["two.out", "0"],
      ].map(([name, text]) => ({
        name,
        mimeType: "text/plain",
        buffer: Buffer.from(text),
      })),
    );
    await page.getByText(/2 件を読み込みました/).waitFor();
    await button("一括実行").click();
    await page.locator('.case-list [data-status="WA"]').waitFor();
    await page.locator('.case-list [data-status="AC"]').waitFor();
    await button("失敗のみ再実行（1）").click();
    await page.getByText(/1 件を再実行しました/).waitFor();
    await button("テストケースを閉じる").click();
    await page.reload();
    await page
      .locator(".file-scroll .selected")
      .getByText("example.rs")
      .waitFor();
    await button("テストケース").click();
    await page
      .locator(".case-list")
      .getByText("two", { exact: true })
      .waitFor();
    assert.equal(await field("保存先の問題").inputValue(), "test-42");
    await button("テストケースを閉じる").click();
    console.log("file import, retry and restored cases passed");
    const sample = join(dir, "fixture");
    await mkdir(sample);
    await writeFile(join(sample, "a.rs"), source);
    await writeFile(join(sample, "a.out"), "6\n");
    await button("互換性").click();
    await field("測定フォルダー").setInputFiles(sample);
    await page.getByText(/測定が完了しました/).waitFor();
    await page.locator(".compat-results").getByText("出力一致").waitFor();
    assert.deepEqual(errors, []);
    console.log("WebView2 compatibility scan passed");
  } catch (e) {
    if (page)
      console.error(
        (
          await page
            .locator("body")
            .innerText({ timeout: 2500 })
            .catch(() => "")
        ).slice(0, 1200),
      );
    throw e;
  } finally {
    await browser?.close().catch(() => {});
    if (app.exitCode === null) app.kill();
  }
}
test().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
