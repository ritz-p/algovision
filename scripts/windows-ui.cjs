// Only the ui-test feature includes the driver and its completion command.
const { mkdtempSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { resolve, join } = require("node:path");
const { spawn, spawnSync } = require("node:child_process");

if (process.platform !== "win32")
  throw Error("Windows with WebView2 is required");
const dir = mkdtempSync(join(tmpdir(), "algovision-ui-"));
const exe = resolve(process.argv[2] || "target/release/algovision.exe");
const run = spawn(exe, ["--ui-test"], {
  timeout: 120000,
  encoding: "utf8",
  windowsHide: !process.env.AV_NATIVE_PICKER,
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: join(dir, "profile"),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--disable-gpu",
  },
});
let output = "",
  checked = false;
run.stdout.setEncoding("utf8");
run.stdout.on("data", (chunk) => {
  output += chunk;
  if (
    process.env.AV_NATIVE_PICKER &&
    !checked &&
    output.includes("WebView2: CHECK_PICKER")
  ) {
    checked = true;
    const check = spawnSync(
      "powershell.exe",
      [
        "-NoProfile",
        "-NonInteractive",
        "-File",
        join(__dirname, "native-picker.ps1"),
        "-AppId",
        String(run.pid),
      ],
      { stdio: "inherit", windowsHide: true, timeout: 30000 },
    );
    if (check.status !== 0) {
      run.kill();
      process.exitCode = 1;
    }
  }
});
run.stderr.pipe(process.stderr);
run.on("close", (code) => {
  console.log(output);
  if (
    code !== 0 ||
    !output.includes("WebView2: PASS") ||
    (process.env.AV_NATIVE_PICKER && !checked)
  )
    process.exitCode = 1;
});
