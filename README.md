# algovision

Rust のコードを編集し、配列・変数・実行行を同期して確認できる Windows 向けデスクトップアプリです。 Rust の一部を独自に解釈します。入力はコンパイルせず、サンプルも編集したコードと同じ経路で評価します。

## すぐに使う

Windows x64 配布フォルダ内の **algovision.exe** を起動してください。ZIP の場合は全体を展開し、WebView2Loader.dll を exe と同じ場所に置いてください。Microsoft Edge WebView2 ランタイムが必要です。開発ツールや WSL は実行には不要です。

1. 起動時はバブルソートの最初の比較で一時停止します。左下の再生ボタンで続きを確認できます。
2. 左のエディタで 2 行目を変更し、**F5** または「実行」を押してください。6 行目の > を < に変えると降順になります。
3. タイムラインを動かして履歴を移動します。棒グラフとセルはいつでも切り替えられます。可視化パネルの変数名から対象を選べます。
4. 上部メニューには全 25 本のサンプルと「自由入力」があります。**迷路の最短経路** を選ぶと、探索の途中から再生できます。下書きはサンプル別にアプリを閉じるまで残ります。**ファイル保存は未実装です。終了前に必要なコードをコピーしてください。**

|操作|キーまたはボタン|
|---|---|
|再評価して再生 / 停止して先頭へ|F5 / Shift + F5|
|再生・一時停止|Space または丸い再生ボタン|
|要点または 1 ステップ移動 / 行移動|← → / Shift + ← →|
|先頭・末尾|再生ボタン列の両端|
|速度|右下の 0.1× ～ 16×、最大（末尾へ移動）|
|検索・置換|エディタで Ctrl + F / Ctrl + H|
|フォント・アニメーション|右上の設定ボタン|
|幅・高さ|各パネルの境界をドラッグ|

文字編集中は矢印と空白がエディタに入力されます。グラフの背景をクリックすると再生用のキーを使えます。「比較」は左右どちらかに配列要素を直接含む比較の回数です。条件判定の総数ではありません。緑の読み取り表示や実行完了表示は整列済み区間を意味しません。

## 同じ入力で比べる

上部の「比較」を開くと、5 種のソートから 2 つを選べます。整数を 1 ～ 24 個入力して「比較を実行」を押し、再生ボタンで左右を同時に進めます。比較や交換などの指標をクリックするとグラフが切り替わります。「サイズ別に計測」で入力の先頭から n 個を取り出し、実測した回数を折れ線と表で比べられます。比較には同梱のソートを使います。

自作コードでは画面下の「計測グラフ」を開きます。比較・交換・配列の更新・関数呼び出し・深さの推移をクリックすると対応する操作に移動します。

## 可視化を試す

**「自由入力」から自分のコードを試せます。** 「自動解析」がオンの場合、入力が止まって 0.75 秒後にアプリ内の Rust サブセットで評価し、途中の状態を表示します。オフにすると編集後の評価を F5 で開始できます。どちらでもコードの構造と実行履歴から表示対象と形式を判定します。「自動判定」にカーソルを合わせると理由を確認できます。判定が難しい場合は通常の配列表示になり、手動でも切り替えられます。

最初は「要点再生」が有効です。比較・交換や現在の探索位置を追えます。「全ステップ」に切り替えると代入や読み取りを 1 件ずつ確認できます。サンプルはソート 3 種、線形探索、二分探索、スタック、キュー、二分探索木、幅優先探索、深さ優先探索、ダイクストラ法、A* 探索、迷路の幅優先探索と A* 探索、ナップサック DP、クイックソート、マージソート、フィボナッチ数列、最大ヒープ、Union-Find、二分探索木の更新、AVL 木、ベルマンフォード法、プリム法、トポロジカルソートです。

**再帰を試す**　「マージソート」を開くと、分割された配列と整列後の戻り値がツリーに並びます。ノード上段の引数をクリックすると呼び出しへ、下段をクリックすると復帰へ移動します。変数パネル上部にはその時点のコールスタックが表示されます。自由入力で自分の再帰関数を書いた場合も同じ表示になります。

[可視化ガイド](docs/VISUALIZATION.md) に自動判定の例、表示方法の切り替え、任意の設定コメント、サンプルを変更する例をまとめています。

## Windows で開発

Rust stable（MSVC）、Visual Studio Build Tools の C++ デスクトップ開発と Windows SDK、Node.js 22 以上、npm、WebView2 を用意します。プロジェクト直下で実行します。

~~~powershell
npm.cmd ci
npm.cmd run tauri -- dev
~~~

配布用バイナリだけを作る場合は次の手順です。

~~~powershell
npm.cmd run build
cargo build --release -p algovision --features custom-protocol
.\target\release\algovision.exe
~~~

## WSL 2 で開発

Linux 側の作業ディレクトリにソースをコピーして作業すると依存物やビルド成果物を Windows と分離できます。検証環境は Ubuntu 26.04、Rust 1.98.1、Node.js 22.22.1、npm 10.9.2 です。WSL 上の Linux GUI 用 WebKitGTK は Windows 向けクロスビルドには不要です。MinGW-w64 の x86_64 用 gcc、binutils（windres と dlltool を含む）、ヘッダーを PATH から利用できる環境で実行してください。

~~~bash
rustup target add x86_64-pc-windows-gnu
npm ci
npm run build
cargo build --release -p algovision --features custom-protocol --target x86_64-pc-windows-gnu
~~~

target/x86_64-pc-windows-gnu/release/ から algovision.exe と WebView2Loader.dll を同じ Windows フォルダにコピーして起動します。CARGO_TARGET_DIR を設定している場合は target をそのパスに読み替えてください。Vite 単体では Rust コマンドに接続できません。

## テスト

~~~bash
cargo fmt --all -- --check
cargo test -p rust-engine
cargo clippy -p rust-engine --all-targets -- -D warnings
npm test
npm run build
cargo clippy -p algovision --release --features custom-protocol --target x86_64-pc-windows-gnu -- -D warnings
~~~

最後のコマンドは WSL クロスビルド向けです。Windows ネイティブの場合は --target とその値を省略します。フロントのテストも Cargo を呼んで実際の Rust イベントを取得します。

## 開発資料

- [設計と実行方式の比較](docs/ARCHITECTURE.md)
- [対応構文・Rust との差異・実行上限](docs/SYNTAX.md)
- [実装状況と検証記録](docs/IMPLEMENTATION_STATUS.md)
- [ロードマップ](docs/ROADMAP.md)
