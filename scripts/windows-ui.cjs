// Only the ui-test feature includes the driver and its completion command.
const { mkdtempSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { resolve, join } = require("node:path");
const { spawnSync } = require("node:child_process");

if (process.platform !== "win32")
  throw Error("Windows with WebView2 is required");
const dir = mkdtempSync(join(tmpdir(), "algovision-ui-"));
const exe = resolve(process.argv[2] || "target/release/algovision.exe");
const run = spawnSync(exe, ["--ui-test"], {
  timeout: 90000,
  encoding: "utf8",
  windowsHide: true,
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: join(dir, "profile"),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--disable-gpu",
  },
});
if (run.error) throw run.error;
console.log(run.stdout);
if (run.stderr) console.error(run.stderr);
if (run.status !== 0 || !run.stdout.includes("WebView2: PASS"))
  throw Error(
    "UI test did not complete. Build with --features custom-protocol,ui-test",
  );
