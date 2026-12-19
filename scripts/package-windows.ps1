# Package only an explicit allow-list from the release build.
[CmdletBinding()]
param(
    [string] $ReleaseDir = (Join-Path $PSScriptRoot '..\target\release'),
    [Parameter(Mandatory)][string] $Destination
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$exe = Get-Item -LiteralPath (Join-Path $ReleaseDir 'algovision.exe')
$loader = Join-Path $ReleaseDir 'WebView2Loader.dll'
$folder = New-Item -ItemType Directory -Path $Destination
$stage = New-Item -ItemType Directory -Path (Join-Path $folder.FullName 'portable')
Copy-Item -LiteralPath $exe.FullName -Destination $stage.FullName
if (Test-Path -LiteralPath $loader -PathType Leaf) {
    Copy-Item -LiteralPath $loader -Destination $stage.FullName
}
Copy-Item -LiteralPath (Join-Path $root 'README.md') -Destination $stage.FullName
Copy-Item -LiteralPath (Join-Path $root 'docs') -Destination $stage.FullName -Recurse

$archive = Join-Path $folder.FullName 'algovision-windows-x64.zip'
Compress-Archive -Path (Join-Path $stage.FullName '*') -DestinationPath $archive -CompressionLevel Optimal
# Smoke-test the unpacked application, outside the build tree and without the UI harness.
$verify = Join-Path $folder.FullName 'unpacked'
Expand-Archive -LiteralPath $archive -DestinationPath $verify
# Use explicit redirected handles even for Windows-subsystem builds.
$smoke = @'
const { execFileSync } = require("node:child_process");
const { resolve } = require("node:path");
const output = execFileSync(resolve(process.argv[2], "algovision.exe"), ["--interpret"], {
    input: 'fn main(){println!("{}", 6 * 7);}',
    encoding: "utf8", windowsHide: true, timeout: 15000,
    cwd: process.argv[2],
});
const lines = JSON.parse(output).Ok.filter(e => e.kind === "Output");
if (lines.length !== 1 || lines[0].text !== "42") throw Error("Unexpected packaged interpreter output");
'@
$smoke | node - $verify
if ($LASTEXITCODE -ne 0) { throw 'Packaged interpreter failed' }
$digest = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
"$digest  $(Split-Path -Leaf $archive)" | Set-Content -LiteralPath "$archive.sha256" -Encoding ascii
Write-Output "$archive  $digest"
