# Rust 対応構文

## 実行できる範囲

|機能|例と制約|
|---|---|
|エントリ|引数・戻り値なしの fn main() 1 個。空の本体も可|
|関数|トップレベルとブロック内の fn。通常の呼び出し、再帰、相互再帰。引数・戻り値は整数、f64、bool、char、String、整数・文字・真偽値の Vec、整数を格納する Option と Result、整数タプル、下記のコレクション。値渡しと参照引数に対応。戻り値なしは型を省略|
|復帰|return、return 式、戻り値を持つ関数の末尾式。末尾の if / else の各ブロックでも値を返せる。途中の return はループを抜けて関数を終了する|
|整数・真偽値|10、-7、0、true、false。変数と式の値は整数、bool、一次元・二次元の整数配列|
|宣言|let x = 2;、let mut done = false;。初期値が必要。同じブロックでも let x = x + 1; のように再宣言できる。新しい変数の型と可変性は以前の宣言から独立する|
|変更|=、+=、-=、*=、/=、%=。配列要素の変更も可。変更対象には mut が必要|
|式|丸括弧、整数の + - * / %、単項マイナス、整数の比較、等値と不等値、bool の !、&&、&#124;&#124;（短絡あり）|
|ビット演算|整数の `&`、`&#124;`、`^`、`<<`、`>>`。右シフトは符号を保持。シフト数は 0 ～ 63 で、左シフト結果も整数の許容範囲内に限る。複合代入も可|
|分岐|if / else if / else を文や値を返す式として使用。初期化、配列要素への代入、関数の引数、return、関数末尾でも使用できる|
|型変換|bool から対応する整数型への as で true は 1、false は 0。整数の as は i8〜i64、u8〜u64、isize、usize が変換先。size は 64 ビット。結果が実行器の整数範囲を超える場合は停止|
|整数メソッド|abs()、abs_diff(x)、pow(n)。指数は u32 の範囲で、結果は実行器の整数範囲まで|
|整列と連結|一次元の整数・文字配列の sort()、sort_unstable()、reverse() と Vec の dedup()。内部の交換は表示用で、標準ライブラリの比較回数と順序は再現しない。use itertools::Itertools と a.iter().join(" ") の組み合わせを解釈できる|
|反復|for i in 0..n、for i in 1..=n、while 条件、loop。範囲は開始時に評価。値やラベルを伴わない break と continue は最内のループに作用|
|分岐と値|match と if let で整数・真偽値リテラル、整数の範囲・選択、_、整数のタプル、Some(x)、None、Ok(x)、Err(e) に対応。ペイロードは整数。match のガード式に対応。文ではブロック、式では値を返す単一の式を使用。網羅性の検査は行いません。is_some、is_none、is_ok、is_err、unwrap、unwrap_or に対応|
|ペアの列|整数ペアの配列・vec! リテラルを表として記録。for (a,b) in pairs.iter().copied()、pairs[i].0 と .1 の読み取りに対応。空の Vec へは整数ペアを push できる。例は examples/branches.rs|
|固定長配列|[1, 2, 3]、[0; 5]、[]|
|可変長配列|vec![1, 2]、vec![0; 4]、vec![]、Vec::new()|
|操作|a[i]、a[i] = v、a.len()、a.swap(i, j)。Vec のみ a.push(v); 、a.pop();、let x = a.remove(i); も使用できる。整数 Vec では pop() の Option と pop().unwrap() が使える。with_capacity(n) は容量を予約せず空の Vec を作り、insert(i,x) で挿入可能|
|二次元配列|[[1,2],[3,4]]、[[0; 5]; 3]、vec![vec![0; w]; h]。全行同じ列数で 1 列以上。a[r][c] の読み書き、a.len() と a[r].len() に対応。行の読み取り、行単位の for と enumerate、行の iter().join() に対応。行全体の置換は対象外|
|出力|println!()、println!("値 = {}", x)、println!("{:?}", a)。複数の位置引数を順に置換。`{ans}`、`{a:?}`、`{{` と `}}` にも対応|

## 参照、構造体、コレクション

「参照・構造体とコレクション」サンプルはキューから整数を取り出し、訪問数を集計します。

|機能|対応する使い方|
|---|---|
|参照引数|整数、bool、char、String、&str、整数・文字・真偽値の Vec とスライス、整数タプル、下記のコレクション。例は fn inc(x: &mut i32) { *x += 1; }、fn update(a: &mut [i32]) { a[0] += 1; }。呼び出し時は &変数、&mut 変数 を明示。受け取った参照引数はその名前で次の関数へ渡せる。スライスは長さ固定。可変参照を含む同じ変数の重複指定を拒否。呼び出し中は引数の値を記録し、復帰時に変更分を呼び出し元に反映|
|構造体|トップレベルで struct Visit { id: i32, count: i32 } のように 1 ～ 64 個の名前付き整数フィールドを宣言。let mut item = Visit { id: 1, count: 0 }; item.count += 1; のように初期化・読み書きする。構造体型を通常の関数に値渡しする操作は対象外|
|HashMap|let mut m = HashMap::new(); で整数キーと整数値の表を作成。最大 4,096 組。m.insert(k,v);、m[&k]、*m.get(&k).unwrap()、m.contains_key(&k)、m.remove(&k);、m.remove(&k).unwrap()、len、is_empty。履歴にはキーと値の順に交互に格納|
|VecDeque|let mut q = VecDeque::new(); で作成。整数 8,192 個または2～4 要素の整数タプルを合計 8,192 セルまで。push_front、push_back、pop_front、pop_back、front、back、len、is_empty、添字アクセス。取り出した値を使うときは q.pop_front().unwrap() または while let Some(x) = q.pop_front() { … }。pop_back も同様。空の取り出しに unwrap を使うと診断を表示|
|BinaryHeap|整数の最大ヒープ。BinaryHeap::new()、push、pop、pop().unwrap()、*h.peek().unwrap()、while let Some(x) = h.pop()、len、is_empty。空の unwrap は診断。内部のヒープ配列を木で描画|
|HashSet|整数の集合。HashSet::new()、insert(x)、remove(&x)、contains(&x)、len、is_empty。挿入と削除は変更があれば true。表示順は挿入順。ヒープと集合はそれぞれ 8,192 要素まで|
|タプル|1 ～ 64 個の整数のローカル変数。let mut pair = (2,3)、pair.0、pair.1 += 1、let (x,y) = pair。整数タプルは引数・戻り値にも指定可能|
|イテレータ|整数配列・Vec・VecDeque の for、&a、iter()、into_iter()、copied()、cloned()、rev()、末尾の enumerate() と (i,x) の束縛。iter().sum::<i32>()、iter().count() に対応。iter() の要素は *x で読み取れる。反復中の変更は対象外|
|use|標準入力用の std::io、proconio::input、proconio::marker の一部。std::cmp::Reverse と std::collections の HashMap、VecDeque、BinaryHeap、HashSet。コレクションは波括弧でまとめてもよい。外部モジュールのロードは行わない|

### VecDeque で座標を扱う

```rust
use std::collections::VecDeque;

fn main() {
    let mut q = VecDeque::new();
    q.push_back((0, 1));
    q.push_front((2, 3));
    while let Some((x, y)) = q.pop_front() {
        println!("{x} {y}");
    }
}
```

上の例では `2 3`、`0 1` の順に表示します。`let mut q: VecDeque<(usize, usize)> = VecDeque::new();` も使えます。型の指定がなければ最初の追加で整数かペアかが決まり、空に戻しても混在できません。

- `q.len()` とキュー画面はペアを 1 要素として数えます。`let (x, y) = q.pop_back().unwrap();`、`q.front().unwrap().0`、`q[i].1`、`for &(x, y) in &q` に対応します。
- 履歴は各ペアを隣り合う整数 2 個として保持し、追加・削除は 1 回の変更として記録します。通常実行では履歴全体の容量制限が先に適用される場合があります。
- 5 要素以上のタプル、入れ子、文字や bool を含むペアは対象外です。

### 最小ヒープと重み付き隣接リスト

入力例「最小ヒープで Dijkstra」に実行可能なコードがあります。`use std::cmp::Reverse;` と `use std::collections::BinaryHeap;` を指定します。

- `let mut pq = BinaryHeap::new();` の後に `pq.push(Reverse((d, u)));` で整数ペアを入れます。`while let Some(Reverse((d, u))) = pq.pop()` で距離が小さい順、同距離なら頂点番号が小さい順に取り出します。`let Reverse((d, u)) = pq.pop().unwrap();`、`len()`、`is_empty()` も使えます。通常実行では最大 4,096 組で、整数の最大ヒープと混在できません。
- `let mut g = vec![vec![]; n];` に `g[u].push((to, cost));` で辺を追加し、`for &(to, cost) in &g[u]` で走査します。通常実行では 1 辺を 2 要素として合計 8,192 要素まで保持します。無向辺を両方向に登録すると 2 辺分になります。`g[u][i]` からタプルを直接取り出す操作は対象外です。

### 整数ペアと集計

入力した整数ペアを `match edges[i] { (0, x) => x, (a, b) => a + b }` のように分解できます。整数の Option と Result では型に応じて `ok_or`、`ok`、`err`、`unwrap_err`、`unwrap_or_default` が使えます。整数配列の集計例は `a.iter().copied().min().unwrap()`、`a.iter().copied().max().unwrap_or_default()`、`a.iter().copied().product::<i32>()` です。

### 文字列・スライス・構造体配列と反復

[サンプル](../examples/pipeline.rs) の出力は `点列 2 [8, 16]` です。

- 文字と文字列のリテラル、String::new、String::from、文字・文字列・整数の to_string、文字の push と文字列の push_str。長さは UTF-8 のバイト数で、文字列は 32 KiB まで。chars().count() と for c in s.chars() は Unicode スカラー値単位です。
- 整数列と文字列の範囲を `&a[1..3]` や `&a[1..=3]` で切り出します。文字列では UTF-8 の境界を指定してください。切り出した値はコピーで、元の更新は反映しません。整数列は to_vec も使えます。
- 同じ型の構造体を列挙した配列や vec! を表として記録します。整数フィールドを `points[i].x` で読み書きできます。
- 整数列の反復に、引数 1 個のインラインクロージャを受ける filter と map を連結できます。例は `xs.iter().copied().filter(|&x| x > 0).map(|x| x * scale).collect::<Vec<i32>>()` です。終端は collect、sum、count です。

一般の参照のローカル変数や返却、可変部分スライス、一般の Option、外側に返すクロージャ、任意のイテレータ連鎖、所有権とライフタイムの検査、任意の標準ライブラリは対象外です。構造体とコレクションは描画のために整数配列へ変換するため、デバッグ出力や変数欄には内部の配列が表示されます。

### 構造体メソッドと列挙型

- 整数の Vec だけを 1 ～ 8 個持つ構造体も扱えます。`let mut uf = UnionFind { parent: vec![0, 1, 2] };` のように初期化し、`impl` の `&self` や `&mut self` を取るメソッドで読み書きします。履歴では `uf__parent` や `self__parent` などの配列に展開されます。コード内に `uf__parent` という名前がある場合は、構造体のフィールドを `uf.parent` と表示して区別します。入力例「構造体で BIT」では最下位の立っているビットを得る `i & i.wrapping_neg()` を使えます。一般の整数型ごとの折り返し演算には対応しません。

[methods.rs](../examples/methods.rs) は整数カウンターの更新と読み出し、列挙型による分岐、文字列の参照渡しを組み合わせます。

- 関数の型パラメータは 1 ～ 4 個を整数として解釈します。例は `fn larger<T: Ord>(x: T, y: T) -> T` です。型引数を明示する呼び出しや where 句は対象外です。Copy、Ord、PartialOrd、Eq、PartialEq を指定できますが、トレイト解決は行いません。
- 整数フィールドの構造体に対し、通常の impl 内で &self または &mut self を受けるメソッドを定義できます。変数に対して呼び出し、メソッド内の self.value などを読み書きします。実行履歴では内部関数名とフィールドの添字に展開されます。関連関数、ジェネリック impl、メソッド連鎖は対象外です。
- 値や判別値の指定がない列挙子を `Mode::Double` のように修飾して、代入・比較・match に使えます。実行器は宣言順に内部整数を割り当てます。異なる列挙型の混用や網羅性を検査しません。
- String と char の参照引数にも対応します。可変参照の変更は復帰時に呼び出し元へ反映します。

## ローカル変数に束縛するクロージャ

`let offset = 2; let add = |n: i64| -> i64 { n + offset }; println!("{}", add(3));` のように、同じスコープで定義して呼び出せます。外側の変数は定義時の値を読み取り専用で記録します。可変キャプチャ、`move`、`async` には対応していません。

クロージャへ `Vec` を変数名で渡すと、元の変数は移動済みになります。元の値を引き続き使うには `f(xs.clone())` のように複製してください。教材で使う通常関数への整数配列の値渡しは従来通りコピーです。

## 所有権と反復子

- 通常の Vec・文字列の変数を `let owner = data;` の形で束縛すると、元の名前を移動済みとして以後の参照と更新を拒否します。複製は `data.clone()` です。固定長の整数配列はコピーします。
- 関数に `&v` や `&mut v` を渡すと、呼び出し時に参照元と可変性を記録します。先に可変借用した変数を後続引数で読んだり、借用中に別の引数で更新したりするとエラーになります。
- 配列の反復では `skip(1).step_by(2).take(3)` のように整数リテラルを指定できます。刻み幅は 1 以上です。rev と step_by は最初のクロージャの前に置きます。`a.iter().map(|&x| x*2).filter(|&x| x>2).skip(1).take(2).sum::<i64>()` のように、map・filter の後で skip・take を使えます。
- 整数の match に `1 | 2`、`3..=5` などを使用できます。println! と vec! の式でも列挙子、self のフィールド、同じ構造体のメソッド呼び出しを使えます。

## シャドーイングと if 式

同じ名前を再度 `let` で宣言する場合は、前の変数を使って右辺を計算した後に新しい変数へ切り替わります。履歴を宣言の前まで戻すと以前の値を確認できます。内側のブロックを抜けると外側の変数が再び見えます。

```rust
fn score(c: char) -> usize {
    return if c == '1' { 1 } else if c == '2' { 2 } else { 0 };
}
fn main() {
    let s = String::from("101");
    let s = s.chars().collect::<Vec<char>>();
    let mut d = vec![0; s.len() + 1];
    for i in 0..s.len() {
        let add = if s[i] == '1' { 1 } else { 0 };
        d[i + 1] = if add == 1 { d[i] + score(s[i]) } else { d[i] };
    }
    println!("{}", d[s.len()]);
}
```

`let add = (s[i] == '1') as usize;` でも 0 または 1 を得られます。値を返す if 式には else と、各分岐の末尾にセミコロンのない式が必要です。選ばれた分岐だけを評価します。分岐の途中で外側へ return、break、continue する if 式には対応しません。

## Rust との違い

- syn が Rust の構文を読み、実行された文と式を評価器が解釈する。到達しない枝の未対応処理を静的に全件検出する機能はない。構文エラーの詳細には syn の英語メッセージを含む。
- rustc の型推論・型検査は行わない。型注釈や整数サフィックスで値域は変わらない。整数の共通範囲は i64::MIN から u64::MAX まで。型ごとのオーバーフローは再現しない。履歴では JavaScript の安全な整数範囲を超える値を十進文字列で保持する。除算はゼロ方向に切り捨てる。負の範囲上限は許容し、負の添字はエラー。
- 上記の直接束縛を除き、値渡し引数や代入などはコピー中心の教育用モデル。ライフタイムの静的解析、すべての移動や型の区別は再現しない。空配列の型推論も不要。
- `format!` は `println!` と同じ書式で String を作り、出力せずに返します。例は `fn label(x: usize) -> String { format!("項目{x:03}") }` です。`{}`、`{:?}`、変数名、ゼロ埋め、浮動小数点の小数桁数、`{{` と `}}` に対応します。引数番号や任意の書式指定には対応しません。
- 一般のジェネリック関数、任意のイテレータ、型の異なる要素を持つタプル、浮動小数点の配列、三次元以上の配列、任意マクロ、外部クレート、ファイル・通信・プロセス操作には対応しない。
- 実行中のエラーでは記録済みステップまで戻れる。構文解析に失敗した場合や実行プロセスが停止した場合は履歴が残らない。位置は 1 始まり。Unicode の補助平面文字を含む行ではエディタの列位置とずれる場合がある。

### 条件付きの反復と値の変換

- 整数列の反復で `xs.iter().any(|&x| x > 0)`、`all`、`xs.iter().copied().find(|&x| x > 2)` を使えます。条件は bool を返します。結果が決まった時点で読み取りを止めます。find は整数を包む Option を返します。添字付きの反復は対象外です。
- 整数を持つ Option / Result の `map` は整数を返すクロージャを、`and_then` は同じ種類の Option / Result を返すクロージャを受け取ります。Result の `map_err` は Err の中身だけを変換します。例は `Some(3).map(|x| x + 1).and_then(|x| Some(x * 2)).unwrap()` です。いずれも引数 1 個のインライン式を使います。
- `let b = Point { x: 7, ..a };` で同じ型の構造体変数 a から省略した整数フィールドをコピーします。

### 整数型パラメータと再帰的な構造体

関数やブロック内の `fn` は、そのブロック全体で宣言より前から使えます。再帰・相互再帰にも対応します。呼び出し先はコード上で最も内側の定義です。外側のローカル変数は引数で渡してください。入れ子の関数に型パラメータや `main` は指定できません。

通常の関数で `fn first<T: Copy, U: Copy>(a: T, b: U) -> T { a }` のように型引数を 4 個まで指定できます。型引数はすべて整数として扱います。制約は Copy、Ord、PartialOrd、Eq、PartialEq の組み合わせに限ります。where 節や任意の型の単相化は扱いません。

```rust
struct Node { key: i32, next: Option<Box<Node>> }
fn main() {
    let head = Node {
        key: 3,
        next: Some(Box::new(Node { key: 8, next: None })),
    };
    let x = head.next.as_ref().unwrap().key;
    println!("{}", x);
}
```

整数と `Option<Box<Self>>` または `Option<Box<型名>>` のフィールドからなるリテラルを入れ子にして初期化します。図の各行が節点、子の列は行番号、−1 は None です。子の有無を is_some / is_none で確認できます。子は読み取り専用で、別の変数で作った子の移動、一般的な Box、任意のポインター操作には対応しません。

整数列の map / filter に filter_map、skip_while、take_while を組み合わせて collect、count、sum で終えられます。条件は真偽値、filter_map は整数の Option を返します。skip_while は初めて条件が偽になった後は判定せず、take_while はその時点で終了します。

## 制限

入力 32 KiB、識別子 80 バイト、括弧などの入れ子 32 段、配列 8,192 要素（二次元では行数 × 列数）、main を除く呼び出しの深さ 32 段、60,000 イベント。評価時はイベント発行ごとに 2 秒の上限を確認し、親プロセスは 5 秒を超える子プロセスを停止する。関数の引数・戻り値、配列の作成・全体代入、出力、依存関係の入力元と式に合計 4 MiB の記録予算（整数 1 個を 16 バイトで換算）を設ける。単一出力の置換途中にも長さ制限がある。これらはデータ量の制限であり、OS のプロセスメモリ総量を固定するものではない。

## 標準入力

エディタ下部の「入力例を開く」から `read_line`、`read_to_string`、`proconio` を選べます。「自由入力」にコードと標準入力をセットし、同じバブルソートで読み方を比較できます。下書きがある場合は置き換え前に確認します。

「標準入力」に次の 2 行を貼り付け、F5 で実行して最後に進むと、どの例でも `[-1, 4, 7]` が出力されます。先頭の 3 は配列長です。

```text
3
7 -1 4
```

### Rust の標準ライブラリ

```rust
use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let n: usize = line.trim().parse().unwrap();
    line.clear();
    io::stdin().read_line(&mut line).unwrap();
    let a: Vec<i32> = line.split_whitespace()
        .map(|x| x.parse().unwrap()).collect();
    println!("{} {}", n, a[0]);
}
```

- [read_line](https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line) は改行があれば改行までバッファへ追記し、読み込んだバイト数を返します。末尾での読み取りは 0 です。内容を置き換えるには `clear()` を呼びます。
- 一括読み込みは `use std::io::{self, Read};` と `io::stdin().read_to_string(&mut buf).unwrap()`、または `std::io::read_to_string(std::io::stdin()).unwrap()` が使えます。
- `let mut it = buf.split_whitespace();` の後で `it.next().unwrap().parse::<usize>().unwrap()` を呼ぶと、区切られた値を順に取り出します。変数欄には取り出した個数が表示されます。`split_ascii_whitespace()`、数値への `map` と `collect`、`take(n)`、文字列リテラルを渡す `expect` にも対応します。

### proconio

```rust
use proconio::{input, marker::Usize1};

fn main() {
    input! {
        n: usize,
        mut a: [i32; n],
        pos: Usize1,
    }
    a[pos] += 1;
    println!("{:?}", a);
}
```

上の 2 行に 3 行目として `2` を加えると、2 番目の要素が 1 増えて `[7, 0, 4]` になります。

- [proconio](https://docs.rs/proconio/latest/proconio/) の `input!` と `proconio::input!` の対応構文をアプリ内で解釈します。複数回呼ぶと、前回の続きから読みます。
- 整数、`bool`、`char`、`String`、整数タプル、長さを前置する `[i32]`、`[[i32; w]; h]`、`[(Usize1, Usize1); m]` が使えます。`Usize1` は正の値から 1 を引き、`Isize1` は符号付き整数から 1 を引きます。
- `Chars` は入力の 1 語を文字に分けます。固定の初期値はありません。例えば `01` は `['0', '1']` になり、`s[i] == '1'` のように比較できます。`Bytes` は同じ入力を UTF-8 バイト列 `[48, 49]` として扱います。文字列からは `let s: Vec<char> = s.chars().collect();` でも文字配列を作れます。
- `Chars` や `let s = vec!['a', '猫'];`、`vec!['x'; 3]` では `for (index, c) in s.iter().enumerate() { println!("{} {}", index, *c); }` と書けます。整数配列でも同様です。`(index, &c)` で受け取るか、`iter().copied().enumerate()` を使うと、`c` は値になります。
- `String` は `for (index, c) in s.chars().enumerate() { println!("{index} {c}"); }` と書きます。`c` は文字そのもので、`index` は Unicode スカラー値ごとに 0 から数えます。例えば `"猫a"` の `a` は 1 番です。

### テストケースと判定

「厳密比較」が既定です。比較方法の切り替え、参照解と同じ入力で検証する方法、WA の調査、操作数の計測については [入力から実行を追う](TRACE_WORKBENCH.md) を参照してください。

「入力例を開く → 行ごとの読み込み」で、各行の整数を合計するコードを選びます。標準入力欄の「テストケース」を開くと、登録がなければ編集中の入力が 1 件目になります。

1. 入力が 12、5、8 の 3 行なら、期待出力に `25` を入力します。
2. 「＋ ケース追加」で 2 件目に `7` と `3` を改行して入力し、期待出力を `12` にします。
3. 「一括実行」を押すと、1 件目は AC、2 件目は WA です。2 件目を選ぶと実際の出力 `10` と差が出た 1 行 2 列目を確認できます。
4. 「この入力で再生」を押すと、選択したケースの標準入力でコードを再実行し、変数の変化を追えます。

|表示|意味|
|---|---|
|AC|期待出力と一致|
|WA|出力が異なる。最初に異なる位置または不足・余分な行を表示|
|RE|入力不足、構文、実行上限などのエラー。次のケースへ進む|
|未判定|「判定する」がオフ。実際の出力のみを確認|

改行コードを統一して末尾の改行 1 つを無視し、空白、大文字小文字、残りの改行を含めて比較します。空の期待出力を判定するには「判定する」にチェックを入れます。判定はアプリ内の実行結果に基づき、外部ジャッジへの送信はありません。「一括停止」で残りの実行を中断できます。

ケース名、標準入力、期待出力、判定設定は編集時に教材ごとに端末内へ自動保存します。最大 32 件で、1 件の標準入力は 4 MiB、期待出力は 1 MiB までです。ケース一覧の保存先は IndexedDB です。初回は従来の保存内容を読み込みます。容量不足などで保存に失敗すると警告が表示されます。「自由入力」の各入力例は同じケース一覧を使います。ケースを削除するには一覧から選んで「削除」を押してください。ケース一覧は履歴 JSON に含めません。

### 読み取り位置とグラフ

値のクリックで格納先とステップに移動します。グラフの方向と頂点番号は表示設定から変更できます。詳しくは [探索と盤面の再生](TRACE_WORKBENCH.md) を参照してください。

標準入力欄の色付きの部分は、現在のステップまでに最後に読み取った範囲です。左右のボタンで前後の読み取りへ移動できます。`read_line` と `lines()` は行、`read_to_string` は残り全体、読み込んだ文字列を空白分割した `next()` は単語、`input!` は宣言した変数ごとに示します。配列をまとめて読んだ場合はその範囲全体です。

「入力例を開く → 辺リストと木」の「木 · 6 頂点」を押すと、図と入力行が対応します。先頭行を `N M`、続く M 行を `u v` またはすべて `u v 重み` とします。連結で辺数が N−1 なら木と判定し、木に限り先頭行を `N` のみにできます。頂点番号に 0 があれば 0 始まり、それ以外は 1 始まりとみなし、無向として描画します。32 KiB 以内の 1〜2,048 頂点、1〜4,096 辺が対象です。64 頂点または 256 辺を超えると、指定頂点の周囲を最大 40 頂点・160 辺に絞ります。頂点検索、頂点クリック、ズームを利用できます。図の推定でコードや標準入力は変わりません。

### 行単位の読み込みと可変長配列

```rust
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let s = line.unwrap();
        println!("{}", s);
    }
}
```

`let mut lines = io::stdin().lock().lines();` で作ったイテレータには `lines.next().unwrap().unwrap()` と `while let Some(line) = lines.next()` が使えます。改行の LF と CRLF は取り除き、空行は空文字列として扱います。

```rust
use proconio::input;
fn main() {
    input! { n: usize, rows: [[i32]; n], names: [String; n] }
    for i in 0..n {
        println!("{} {:?}", names[i], rows[i]);
    }
}
```

例えば `3 2 7 4 0 1 9 東京 大阪 札幌` を渡すと、各行の先頭の数が行の長さになります。2 行目は空です。`[String]` は先頭で文字列の個数を読みます。各文字列は空白で区切られ、文字列の `.len()` は UTF-8 のバイト数です。行ごとの長さと添字参照、整数の要素更新、行の反復に対応します。行の追加や行全体の差し替えには未対応です。

可変長配列と文字列配列の切り出しは行単位です。上の例で `let first = rows[..1].to_vec();` は `[[7, 4]]`、`&rows[1..=2]` は `[[], [9]]`、`&names[1..]` は `["大阪", "札幌"]` になります。切り出した値はコピーで、空の行も 1 行として数えます。`let copy = (rows.clone());` のように括弧で囲んだ場合も行の区切りを保ちます。

### 三次元配列・タプル配列・連続入力

```rust
use proconio::{input, marker::Usize1};
fn main() {
    input! { n: usize, cube: [[[usize; 2]; 2]; n] }
    input! { m: usize, edges: [(Usize1, Usize1, i64); m] }
    let (u, v, w) = edges[0];
    println!("{} {} {} {}", cube[0][1][0], u, v, w);
}
```

入力 `1 1 2 3 4 1 1 2 8` の出力は `3 0 1 8` です。次の `input!` は同じ入力の続きから読みます。固定サイズの三次元整数配列は奥の二次元を一列に並べて記録します。重み付き辺は `edges[i].2` や `for &(u, v, w) in &edges` でも扱えます。

### 畳み込みと平坦化

- 整数配列で `a.iter().fold(0, |s, &x| s + x)` や `a.iter().fold(0, |s, x| s + *x)` を使えます。`a.iter().copied().reduce(|x, y| x.max(y))` は空のとき `None` になります。
- `a[1..].iter().flat_map(|&x| [x, x + 1]).collect::<Vec<_>>()` や `matrix.iter().flat_map(|row| row.iter().copied()).sum::<i32>()` に対応します。`flat_map` は集計や収集の直前に置き、整数配列・範囲または二次元配列の行を展開します。展開後の要素数にも配列の上限があります。
- 読み取り専用の `fn total(s: &[i32]) -> i32` に `total(&a[1..])` のように渡せます。スライスは値を切り出して扱います。

### 整数のペアと隣接リスト

- 一次元の整数列では `for (i, &x) in a.iter().enumerate()` や `for (&x, &y) in a.iter().zip(&b)` を使えます。`zip` は短い列の末尾で終了します。
- ペアを直接 `collect::<Vec<_>>()` する場合は 4,096 組までです。`a.iter().zip(&b).map(|(&x,&y)|x+y).collect::<Vec<_>>()` のように、最初に `map` または `filter_map` で整数に変換して後続の処理に渡すこともできます。ペアの入れ子には未対応です。
- `let mut g = vec![vec![]; n];` または `let mut g = vec![Vec::new(); n];` で整数の隣接リストを作成できます。`g[u].push(v);` で辺を追加し、`for &v in &g[u]` や `for &v in g[u].iter()` でたどれます。無向にする場合は逆方向の辺も追加します。行数、要素数の合計ともに 8,192 までです。反復中の変更は避けてください。

### 通常実行の制限と保存

入力は実行前に用意し、毎回先頭から読みます。UTF-8 で 32 KiB まで、整数は既存の正確に扱える範囲、配列・行列は各変数につき合計 8,192 要素まで（文字列配列は合計 8,192 文字まで）です。浮動小数点の配列、任意のイテレータ連鎖、対話式の入力待ち、外部クレートの実行には対応していません。

標準入力はサンプル別の下書きに含まれます。履歴 JSON にも保存されるため、共有前に内容を確認してください。標準入力を記録していない古い JSON は空入力で再検証します。

## 大規模実行

標準入力バーの「大規模実行」を開き、入力を貼り付けて「実行・計測」を押します。ダイアログ内の変更は閉じると破棄されます。

|項目|既定値・上限|
|---|---|
|標準入力・出力|入力 4 MiB、出力 1 MiB、ソース 32 KiB|
|整数配列・矩形行列|各 40 万要素。軽量履歴の整数・bool の繰り返し初期化（1・2 次元）は各 250 万要素まで。文字列の行、ペア、特殊コンテナなどには個別の制限があります|
|ステップ数|既定 200 万、最大 500 万|
|評価時間|既定 5 秒、最大 10 秒。別途、起動と通信を含む 14 秒の監視があります|
|負荷表示|評価開始から結果組み立てまでの時間、評価イベント数、Windows 評価プロセスのピークワーキングセット。画面やコンパイラのメモリは含みません|

「出力のみ」は全履歴を作らずに判定します。「軽量履歴」は宣言・更新・交換・削除を記録し、元のステップ番号と行を残します。変数名と関数名は完全一致で指定します。ループ開始行を指定するとそのループのソース行範囲に絞ります。条件を組み合わせた場合はすべてを満たす最初の変更から指定間隔で最大 1 万件を保存します。大量の複製などで累積データ量の制限に達する場合があります。

「チェックポイント」を選ぶと保存済みの時点の配列と変数を再実行せずに表示します。保存間隔は 256 ステップから始まり、64 件または配列要素・名前などの合計コスト 48 万を超えると間隔を倍にして間引きます。

「復元ステップ」に元の番号を入れ「ここまで復元」を押すと、記録間隔で省かれた時点も確認できます。保存済みのステップと直近の復元結果を再利用し、それ以外は先頭から指定位置まで再実行します。スカラーは最大 128 個です。「終了時に戻す」で元の結果に戻ります。「実行負荷の内訳」のステップ数は全実行に対する集計です。行別の回数は文の実行開始、関数別は呼び出しを数えます。所要時間を行や関数に割り振った値ではありません。

通常実行の上限エラーから「軽量履歴で開く」で同じ入力を引き継げます。`let mut dp = vec![vec![vec![0; w]; h]; d];` のような整数の三次元配列では、軽量履歴の層番号を選び、行と列を移動します。高さと幅は正の値を指定します。表示は一度に最大10行×12列です。

実行後の配列は main の外側ブロックに残る配列が対象です。可変長行を除き、最大 64 個・合計 40 万要素を保持します。これより大きい配列は計算と変更履歴の対象ですが、全体のスナップショットは省略します。宣言時の全要素の複製を省き、累積データ量の上限は維持します。「二次元配列 · 隣接行列」の例で `a: [[usize; n]; n]` を試せます。形状、文字型、変数名、対称性から用途を推定し、手動でも切り替えられます。表示する範囲は先頭位置、または行・列で移動します。

### rustc と照合

端末の Rust に `rustup target add wasm32-wasip1` でターゲットを追加します。「rustc と照合」を押すと、同一入力でアプリと Rust の出力を比較できます。コンパイラ自体はホストで動作するので、信頼できるコードに限ってください。単一ファイルの Rust 2021 が対象で、外部ファイル読込、属性、unsafe、外部クレートの取得には対応しません。

「rustc と照合」では `proconio` や `input!` を使うコードに対し、同梱の proconio 0.5.0 本体を WASI 向けにコンパイルし、`--extern` で渡します。照合時にネットワークから依存を取得せず、ビルドスクリプトや derive 機能も使いません。コンパイル時間の上限はクレートとユーザーコードの合計です。通常の可視化は引き続きアプリ内で解釈するため、照合できるのは双方で実行できる構文です。

コンパイルは最大 15 秒、生成物は 8 MiB までです。Wasm を専用 Worker で実行します。線形メモリは最大 64 MiB、実行は 2 秒までで、ファイルやネットワークにはアクセスできません。Wasm の usize は 32 ビットです。独自評価器は整数型の値域を区別しないため、結果が異なる場合があります。

### テストケース

「高速判定」は既定の大規模実行設定で出力だけを比較します。32 KiB を超える入力が一つでもある場合は一括実行が自動で高速判定になります。その大きさの入力は詳細再生できません。「愚直解と比較」で WA になったケースの「反例を縮小」は入力 128 KiB まで、最大 64 候補を試します。N と数列、N M と辺リストでは要素数・辺数も調整します。双方が正常終了して WA が続く場合のみ、縮小結果を別のケースに追加します。問題固有の制約や最小性は保証しません。

「愚直解と比較」に参照解を入力し、ケースを 2 件分空けておくと「ランダムテスト」を使えます。生成形式、サイズ、シード、試行回数（1〜1,000 回）を指定します。シードを 1 ずつ増やして比較し、最初の WA で止めて元の入力と、縮小に成功した場合はその入力も追加します。実行エラー時は該当入力を残し、縮小を行いません。

「入力生成・計測」の操作数から計算量を推定します。成功した異なるサイズが 5 点以上かつ最大 N が 6 以上のとき、定数や対数、線形、線形対数、二次、三次、指数の候補と比較します。R² は測定範囲への当てはまりであり、計算量の証明ではありません。

### 真偽値・出力・ビット更新

`vec![false; n]` や `vec![vec![false; w]; h]` は添字で読み書きでき、履歴では true / false で表示します。整数の `&=`、`|=`、`^=`、`<<=`、`>>=` に対応します。`print!` は改行せずに出力し、整数には `{:04}` など幅 1024 までのゼロ埋めを指定できます。

### タプル列と分岐

空の Vec への push と VecDeque の両端操作は整数 2～4 個のタプルに対応します。合計 8,192 セルまでで、空になっても幅は維持します。if let Some((x,y)) = q.pop_front()、Some((1,2))、while let、添字・位置フィールドと for を使用できます。異なる型を含むタプルの操作は「文字や文字列を含むコレクション」を参照してください。

### 整数コレクションと探索

- 関数の引数と戻り値には、整数の `HashMap` / `BTreeMap` / `HashSet` / `BinaryHeap`、整数または整数2～4個のタプルを入れる `BTreeSet` / `VecDeque` / `Vec`、整数タプルを指定できます。型名と型引数を明記します。例は `fn visit(s: &mut BTreeSet<(usize, usize)>, p: (usize, usize)) -> bool { s.insert(p) }` です。`&` と `&mut` の引数は次の関数に転送できます。値渡しで集合・マップ・キューを渡した後も元の変数を使うときは `.clone()` で複製します。参照の戻り値、任意の深さの入れ子、任意のジェネリック型は対象外です。
- `BTreeSet` の要素は整数または整数2～4個のタプルです。`new()`、`BTreeSet::from([(1, 3), (1, 2)])`、`insert`、`remove`、`contains`、`get`、`pop_first()`、`pop_last()`、`while let Some((x,y)) = s.pop_first()` に対応します。タプルは辞書順で比較し、反復と `range((1, 0)..)` にも使えます。通常の履歴では全フィールド合計で最大8,192個です。
- `BTreeSet` では `for (i, x) in s.iter().enumerate() { println!("{} {}", i, *x); }` や `for (i, &(x, y)) in s.range((1, 0)..).rev().enumerate() { println!("{i} {x} {y}"); }` が使えます。範囲と順序が決まってから 0 から数えるため、逆順でも最初の要素は 0 番です。タプルは `(i, p)` で受け取り、`p.0` や `*p` で読むこともできます。
- BTreeMap / BTreeSet はキー順に反復します。整数キーと整数値、range、keys / values、next / next_back、集合の first / last、マップの first_key_value / last_key_value に対応します。HashMap と BTreeMap で `*m.entry(k).or_insert(0) += 1` と or_default() が使えます。
- 整数列・タプル列の sort_by_key / sort_unstable_by_key は整数、Reverse、複合キー、sort_by / sort_unstable_by は cmp と then / reverse を使った比較式に対応します。二分探索には binary_search、binary_search_by、binary_search_by_key、partition_point を使えます。
- 整数列と有限範囲から itertools の permutations(k) / combinations(k) を for または count() で列挙できます。入力は 8,192 要素までで、各候補はステップ上限に含みます。任意のイテレータ連鎖は対象外です。

### 数値

`usize::MAX`、`i64::MAX`、`1usize << 60` を整数のまま計算します。usize / isize は 64 ビットです。有限の f64 スカラーはリテラル、標準入力、四則演算、剰余、比較、整数との as 変換、sqrt / powi / powf / hypot / abs / floor / ceil / round / sin / cos / tan、`{:.3}` などの出力に対応します。NaN・無限大は診断で停止します。f32 や小数の配列、任意の関数シグネチャは対象外です。ウォッチ式など JavaScript 上の整数計算には安全な整数範囲の制限があります。

### 文字の部分列と再結合

文字配列の `let part = &s[l..r];` は文字の型を保ちます。`part.iter().rev().collect::<String>()` は文字列、`part.iter().copied().collect::<Vec<char>>()` は文字配列を作ります。文字列には `chars().nth(i)`、文字には `as u32` や `to_digit(10)` が使えます。文字の Vec には `push('猫')` で追加できます。文字配列の添字は文字単位、String の範囲は UTF-8 のバイト単位です。

### 宣言と範囲

標準コレクション、`std::cmp::{min,max,Reverse}`、`std::iter::FromIterator`、`proconio::*` と marker をグループで import できます。外部コードのロードは行いません。ファイル直下のスカラー定数は定数式で初期化できます。整数範囲は `(0..n).rev()`、`(1..=n).collect::<Vec<_>>()`、`(1..n).sum::<usize>()` などに対応します。集計・収集には配列の要素数上限が適用されます。整数列から Vec、VecDeque、HashSet、BTreeSet を from_iter で作れます。

### 行・タプルと参照

- `for (i, row) in a.iter().enumerate()`、`for x in &g[i] { println!("{}", *x); }`、`for row in grid { println!("{}", row.iter().collect::<String>()); }` に対応します。行は読み取り用のコピーです。
- 整数タプルの比較・辞書順 sort、`pairs.iter().map(|&(x, _)| x)`、`BTreeMap` の `pop_first()` / `pop_last()` が使えます。
- `any(|x| *x == 2)`、`all(|x| *x)`、`filter(|x| **x == 'a').count()` など、反復元や述語の参照を区別します。

### 文字や文字列を含むコレクション

- `input!{ pairs: [(String,usize);n], queries: [(usize,char);q], points: [(f64,f64);n] }` のようなタプル配列を読み、添字、位置フィールド、分解、for で取り出せます。`[char;n]` は空白区切りの文字を読みます。
- `VecDeque` には `(String,usize)` などのタプルを push_front / push_back し、pop_front / pop_back と unwrap、if let、while let で取り出せます。文字、文字列、整数タプルは HashSet のキーに使えます。
- 文字キーの HashMap、`*m.entry(c).or_insert(0) += 1`、`m.entry(k).or_insert(vec![]).push(x)`、`vec![HashSet::<usize>::new();n]`、`vec![None;n]` の整数 Option、文字列の Vec に対応します。
- 異なる型のフィールドや入れ子を含む場合は、更新されたコレクション全体を Rust 風の文字列表記で履歴に残します。各セルの個別編集と任意の深さの入れ子には対応していません。

### 関数での受け渡し

- `fn dfs(g: &Vec<Vec<usize>>, u: usize, seen: &mut Vec<bool>)` のように、行ごとに長さが異なる隣接リストと訪問済みフラグを再帰関数に渡せます。関数内で行に追加した要素も呼び出し元に反映されます。
- `Vec<char>`、`&[char]`、`&[bool]`、二次元の数値・文字・真偽値配列、`&HashMap<usize, Vec<usize>>`、`HashSet<(usize, usize)>`、`VecDeque<(String, usize)>` などに対応します。`&str` の引数には文字列リテラルや `&s[l..r]` も渡せます。
- `f64` の引数と戻り値は有限値のみです。`i128` と `u128` は実行エンジンの整数範囲（i64::MIN ～ u64::MAX、u128 は非負）で扱います。128 ビット全域の計算や Rust の型検査全体は再現しません。

### 参照・コレクションと文字列

- `for k in &a { if let Some(v) = m.get(k) { ... } }` のように、既存の参照を整数マップや集合のキーにできます。
- `for (i,x) in a.iter_mut().enumerate() { *x += i; }`、`for x in &mut a`、`rows.iter_mut().for_each(|row| row.sort_unstable())` は要素または行を更新します。行の長さを変える操作には対応していません。
- `vec![HashMap::new(); n]`、`vec![BTreeSet::new(); n]` から添字で取り出したコレクションの挿入、検索、削除、長さの取得に対応します。入れ子の BTreeSet は整数キーを昇順で保持します。
- 整数変数への `(l,r) = match t { ... };` は右辺全体を先に評価します。
- 文字列の `contains`（文字・文字列）、`for c in s.chars().rev()`、`split_off` が使えます。分割位置は String では UTF-8 のバイト境界、整数・文字・bool の Vec では要素番号です。

### 反復と競技プログラミング向けの拡張

- `for (i, c) in s.iter().enumerate().skip(1)` は、スキップ前に付けた添字を維持します。`take` も組み合わせられます。
- 整数範囲の `map`、`filter`、矩形・可変長の整数行に対する `flatten`、スカラーを返す `map(...).join(",")` に対応します。
- `itertools::Itertools` の一部を組み込みで扱います。`collect_vec`、整数列の `counts`、整数・文字の `sorted`、`dedup`、`unique`、整数・文字の順列の列挙と `permutations(k).unique().count()` が対象です。順列の重複除去で保持する値は最大40万要素です。生成中にもステップ・時間の上限を適用します。
- `superslice::Ext` または `superslice::*` を使う昇順整数列の `lower_bound(&x)` と `upper_bound(&x)` に対応します。整列済みであることは呼び出し側で確認してください。
- 任意のクレートの読み込みや、上記のすべての連鎖・型の組み合わせには対応していません。

### UnionFind と ModInt

ファイル先頭の `use` で次の型を取り込む場合は、実行器内の基本操作を利用できます。ネットワークや外部クレートのコードは使用しません。

```rust
use petgraph::unionfind::UnionFind;
use ac_library::modint::ModInt998244353 as Mint;

fn main() {
    let mut uf = UnionFind::new(4);
    uf.union(0, 2);
    println!("{}", uf.equiv(0, 2)); // true
    let a = Mint::new(10);
    println!("{}", (a.pow(3) / a).val()); // 100
}
```

- UnionFind は `new`、`find`、`equiv`、`union` が対象です。各節点に親とランクの2セルを使い、併合時の更新を記録します。自作の同名構造体・任意の impl への対応とは別です。
- `ac_library::ModInt998244353` と `ac_library::modint::ModInt998244353` は別名も使えます。単一の値に対して `new`、四則演算、負号、非負整数の `pow`、`inv`、`val`、表示を扱えます。法は 998244353 固定です。ゼロ除算や 0 の逆元はエラーになります。配列・関数境界を越えての剰余型の保持や別の法には対応していません。

上下左右の移動などには `for &(dx, dy) in [(1, 0), (!0, 0)].iter()` の整数タプル列と、64ビットまでの整数の `wrapping_add` / `wrapping_sub` を使えます。

### 可変長の行と複合型

- 整数・文字・bool の行を空の Vec に push し、添字で行を置換できます。行ごとの contains、insert、pop、sort、sort_by、reverse、整数行の合計に対応します。可変長行は最大 8,192 行です。
- 可変長の配列、集合、マップを要素とする Vec と、配列や集合を含むタプルは、変更ごとに複合値を記録します。深い入れ子での更新やメソッド連鎖には未対応の組み合わせがあります。
- 三次元 bool 配列は整数の三次元配列と同じく直方体が対象です。整数と bool のペアや Option の配列は複合値として読み書きできます。

### マップと最小ヒープ

- 整数のマップは `let count = map.entry(key).or_insert(0); *count += 1;` に対応します。配列への `get_mut(&key).unwrap().push(x)`、`entry` 経由の配列への追加・集合への挿入も扱います。
- 整数の `BTreeMap` で `let mut it = m.range(lo..hi);` とすると、範囲内の要素を保存し、`next()` と `next_back()` で両端から消費します。配列を値とするマップの `range_mut` では行の読み出しに対応します。行の書き戻しと借用検査には未対応です。
- `BinaryHeap` は整数の `Reverse(x)`、ペア全体を昇順にする `Reverse((d, i))`、同じ距離なら大きい添字から取り出す `(Reverse(d), i)` に対応します。文字と添字のペアは `let Reverse((c, i)) = heap.pop().unwrap();` で取り出せます。

### 入力・式・関連関数

- `input! { _: usize, (a, mut b): (usize, usize) }` のように、読み捨てとタプル束縛を併用できます。
- `String` の `+= &str`、文字の範囲と大小変換、`char::from_digit`、整数の `from_str_radix` に対応します。変換失敗時は Option / Result で判定できます。ParseIntError の詳細は保持しません。
- 整数範囲の `step_by` と `for i in 1..`、二分探索の `unwrap_or_else`、参照同士の min / max、同じ大きさの行列を受け取る再代入に対応します。終端を省略した場合もステップ上限が適用されます。
- 関数内の単純な定数と、末尾に値を置くブロックを扱えます。ブロック式を途中で抜ける制御移動は未対応です。
- 通常の impl の関連関数は関数呼び出しに変換します。構造体を返す場合は `let u = UnionFind::new(n);` の形で呼び出します。コンストラクタ内の単純な let・for と、末尾の Self または型名による構造体リテラルに対応します。トレイト、ジェネリックな impl、任意の借用検査は対象外です。
