# 実装状況

2026-12-15　algovision 0.1.0 / Phase 1 完了。Windows x64 で起動と操作を確認済み。

## 実装した範囲

- Tauri v2、React、TypeScript strict、Vite、Zustand、Monaco、SVG。日本語ダーク UI、パネル境界ドラッグ、検索、文字サイズとアニメーションの設定。
- Rust 部分インタプリタ、位置付きイベント、変数と直前値、配列の棒グラフ・セル、比較と交換、再生・停止・ステップ移動・シーク・速度、コンソール、実行ログ（現在位置までの直近 150 件）。
- バブル・選択・挿入ソート。examples/*.rs を Vite の raw import と Rust 統合テストで共有。
- 評価の分離、キャンセル、上限制御、エラー位置表示。詳しい制限は [対応構文](SYNTAX.md) を参照。

## 検証記録

WSL 2 Ubuntu 26.04 で cargo fmt --check、Clippy（エンジン全ターゲット、Windows アプリのリリース、警告をエラー扱い）、Rust 単体 2 件、統合 7 件、Vitest 4 件、tsc、Vite、Windows GNU リリースビルドが成功。コマンドは [README](../README.md) に記載。

|検証内容|観測した結果|
|---|---|
|指定プログラム|126 イベント、[1, 2, 3, 5, 8]、配列比較 10、交換 7。Windows の画面と Rust テストで一致|
|比較と交換|ステップ 14 で 6 行目の比較と黄色の 2 要素、17 で 7 行目の交換と赤い 2 要素。直前値も確認|
|操作|再生中のセル切り替え、末尾から 16 へシーク、1 ステップ進めて 17 から再開し同じ最終結果を確認|
|復元|0 ～ 126 の全位置から残りの差分で同じ状態に到達。長い別入力で 128・256 境界を含むシークも確認|
|変更した入力|降順 [8, 5, 3, 2, 1]、空配列 []、0 と負の重複を含む [-5, -5, 0, 4]。最終版 exe の評価モードでも照合|
|診断|Windows 画面で vec! の先頭要素だけを消して F5。2 行 24 列に下線とコンソール診断。Undo 後に再実行可能|
|制限|while true {} は上限エラー、foo() は未対応、構文不正は構文エラー。Rust テストと Windows exe の評価モードで確認|

## 留意点と次の作業

- Rust 全言語やネイティブ実行時間は扱わない。Windows GNU 版は WebView2Loader.dll を同梱。署名・インストーラーは未作成。ネイティブ MSVC ビルド、Linux/macOS GUI は未検証。
- Vite は Monaco を含むメイン JS（約 2.65 MB、gzip 約 697 KB）のサイズを警告する。アプリにローカル同梱しており起動は確認済み。60 FPS は未計測。
- Phase 2 では関数定義・再帰・フレーム ID をイベント契約の両側に追加し、深度制限と復元のテストを先に書く。ファイル管理、永続化、停止位置、分析も対象。現状、編集中のコードは終了時に失われる。
- 実行例を追加するときは examples/、src/samples.ts、crates/rust-engine/tests/execution.rs を更新。イベントを変更するときは crates/trace、src/playback/types.ts、history.ts、describe.ts、tests/history.test.js を同時に確認する。
