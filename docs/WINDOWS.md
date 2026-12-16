# Windows 版の配布と性能測定

## 使い方

Windows x64 と Microsoft Edge WebView2 ランタイムを使用します。

- 通常のセットアップでは `algovision-setup-x64.exe` を起動します。現在のユーザーの `%LOCALAPPDATA%\Programs\algovision` に配置し、スタートメニューと「インストールされているアプリ」に登録します。削除する場合はアプリを終了してから Windows の設定でアンインストールします。
- ZIP は展開後に `algovision.exe` を起動してください。WebView2Loader.dll は同じフォルダーに置きます。
- 今回の配布物は未署名です。入力したコードは終了前にコピーするか、実行して履歴と一緒に JSON へ書き出してください。

## インストーラーの生成

リポジトリ直下で `npm ci` と `npm run build` を実行し、Tauri の実行ファイルと対応する WebView2Loader.dll を用意します。WSL では Rust の Windows GNU ターゲット、MinGW-w64、NSIS 3 を使います。ネイティブ Windows でビルドする場合は出力ディレクトリを読み替えてください。

```sh
cargo build --locked -p algovision --release --features custom-protocol --target x86_64-pc-windows-gnu
payload="$PWD/target/algovision-170-windows-x64"
mkdir -p "$payload"
cp "${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-gnu/release/"{algovision.exe,WebView2Loader.dll} "$payload/"
cp docs/{SYNTAX,VISUALIZATION}.md "$payload/"
cp README.md "$payload/はじめに.txt"
makensis -INPUTCHARSET UTF8 -DPAYLOAD="$payload" scripts/installer.nsi
```

配布用には「はじめに.txt」を同じ名前の案内文に差し替えられます。セットアップは payload の親フォルダーに出力されます。

PowerShell で新規ディレクトリに展開を試すには次のコマンドを使います。/PORTABLE はショートカット・アンインストーラー・レジストリ登録を省きます。/D は最後に置きます。

```powershell
$target = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
Start-Process -FilePath .\algovision-setup-x64.exe -ArgumentList "/S /PORTABLE /D=$target" -WindowStyle Hidden -Wait
Get-ChildItem -LiteralPath $target | Get-FileHash
```

## 履歴の描画ベンチマーク

Node.js 22、Playwright と Chromium を使います。リポジトリの依存関係と別に Playwright を用意する場合は NODE_PATH でその node_modules を指定します。実行時に前の版と現在の版のディレクトリを引数に渡せます。

```sh
prior=$(mktemp -d)
git archive 3b304d7 src/playback | tar -x -C "$prior"
node scripts/history-benchmark.cjs "$prior" . . "$prior"
```

実際の Rust 実行器で 1,024 要素に 8,000 回上書きし、40,005 イベントの履歴を生成します。1 フレームあたり 12 ステップずつ逆方向にシークし、Canvas に 1,024 本の棒を 96 フレーム描きます。sum は描画した配列の合計です。heapBytes はイベント本体を読み込んだ後と測定終了後の GC 後の JavaScript ヒープの差です。アプリ全体のメモリや Windows の GUI の FPS はこの測定に含みません。

|測定項目|前の版|今回|
|---|---:|---:|
|合計値|724,628,480|724,628,480|
|再適用イベント|95,785|56,955|
|保持した中間状態|16|14|
|ヒープ増分（バイト）|621,384|591,404|
|シーク合計（ミリ秒、2 回）|28.7 / 23.9|7.3 / 8.7|
|描画 FPS（概数）|60|60|

WSL の Chromium における参考値です。入力の形状、端末や負荷により変動します。
