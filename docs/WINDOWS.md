# Windows 版の配布と性能測定

## 使い方

Windows x64 と Microsoft Edge WebView2 ランタイムを使用します。

- 通常のセットアップでは `algovision-setup-x64.exe` を起動します。現在のユーザーの `%LOCALAPPDATA%\Programs\algovision` に配置し、スタートメニューと「インストールされているアプリ」に登録します。削除する場合はアプリを終了してから Windows の設定でアンインストールします。
- ZIP は展開後に `algovision.exe` を起動してください。WebView2Loader.dll は同じフォルダーに置きます。
- 今回の配布物は未署名です。実行履歴を残すには JSON に書き出してください。

## ファイルと下書き

- 「学習」で教材を選び、「デバッグ」でファイルのツールバーを表示します。「比較」からコード比較とグラフ比較を選べます。表示を切り替えても編集中のソースはそのままです。
- Ctrl + O で UTF-8 の .rs（最大 1 MiB）を開きます。通常の実行上限はソース 32 KiB です。Ctrl + N で新しいタブを作り、時計のボタンから最近のファイルを最大 10 件まで開けます。タブ名の • はソースの未保存の変更を示します。
- 新規タブ、自由入力、教材では初回の Ctrl + S で保存先を選択します。次回からは Ctrl + S で同じファイルに保存します。保存先の選択中に画面が見えない場合は Alt + Tab で切り替えてください。元ファイルの変更を検出した場合は保存を中止します。Ctrl + Shift + S で別のファイル名を指定してください。教材と自由入力の保存先は新しいタブで開きます。入力と停止位置は .rs には入りません。
- 開いたままのタブ、サンプルの編集、標準入力、ブレークポイントと条件は WebView2 の IndexedDB に保存されます。次回はローカルの下書きから復元します。ファイルのアクセス許可が再度必要になる場合があります。端末の共有時や機密データの入力には注意してください。保存領域を消去すると下書きも消えます。
- ファイル選択 API が使えない環境では、ファイル入力で開き、保存するときはファイル名を入力してダウンロードします。この場合は上書きやファイル履歴を利用できません。
- エディタで Ctrl + Space を押すとスニペットや変数名を補完できます。変数にカーソルを合わせると宣言から推定した型や再生位置の同名変数の型を確認できます。黄色の下線は一部の未対応構文に対する簡易警告です。型推定と候補は Rust コンパイラの解析結果と異なることがあります。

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

## 下書きの履歴

デバッグ画面の時計アイコンで「下書きと閉じたタブ」を開きます。編集開始前の状態をタブごとに1分間隔で、タブを閉じたときには閉じる直前の状態を保存します。全体で最新12件を端末内に保持します。「下書き履歴を消去」で削除できます。復元先は元のファイルと連動しない新規タブです。必要なら Ctrl+S で保存してください。

同じ作業データに別ウィンドウから書き込みがあった場合、古いウィンドウの自動保存を停止して警告します。変更を別名保存してから開き直してください。実ファイルの外部変更も引き続き保存時に検査します。

Windows CI は専用の WebView2 プロファイルで Ctrl+S を送り、テストウィンドウ所有の保存ダイアログを検出してキャンセルします。その後の書き込みと上書きは隔離されたテスト用ファイルで確認します。
