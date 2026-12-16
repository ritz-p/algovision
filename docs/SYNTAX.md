# Rust 対応構文

## 実行できる範囲

|機能|例と制約|
|---|---|
|エントリ|引数・戻り値なしの fn main() 1 個。空の本体も可|
|関数|トップレベルの fn。通常の呼び出し、再帰、相互再帰。引数・戻り値は整数、bool、char、String、整数の Vec、整数を格納する Option と Result。値渡しと参照引数に対応。戻り値なしは型を省略|
|復帰|return、return 式、戻り値を持つ関数の末尾式。末尾の if / else の各ブロックでも値を返せる。途中の return はループを抜けて関数を終了する|
|整数・真偽値|10、-7、0、true、false。変数と式の値は整数、bool、一次元・二次元の整数配列|
|宣言|let x = 2;、let mut done = false;。初期値が必要。内側のブロックで別の変数を宣言できる|
|変更|=、+=、-=、*=、/=、%=。配列要素の変更も可。変更対象には mut が必要|
|式|丸括弧、整数の + - * / %、単項マイナス、整数の比較、等値と不等値、bool の !、&&、&#124;&#124;（短絡あり）|
|ビット演算|整数の `&`、`&#124;`、`^`、`<<`、`>>`。右シフトは符号を保持。シフト数は 0 ～ 63 で、左シフト結果も整数の許容範囲内に限る。複合代入には未対応|
|分岐|if / else if / else を文または関数末尾の分岐として使用|
|反復|for i in 0..n、for i in 1..=n、while 条件、loop。範囲は開始時に評価。値やラベルを伴わない break と continue は最内のループに作用|
|分岐と値|match のパターンは整数・真偽値リテラル、整数の範囲・選択、_、Some(x)、None、Ok(x)、Err(e)。ペイロードは整数。文ではブロック、式では値を返す単一の式を使用。ガードや網羅性検査は未対応。is_some、is_none、is_ok、is_err、unwrap、unwrap_or に対応|
|ペアの列|整数ペアの配列・vec! リテラルを表として記録。for (a,b) in pairs.iter().copied()、pairs[i].0 と .1 の読み取りに対応。ペアの push や個別フィールドへの代入は未対応。例は examples/branches.rs|
|固定長配列|[1, 2, 3]、[0; 5]、[]|
|可変長配列|vec![1, 2]、vec![0; 4]、vec![]、Vec::new()|
|操作|a[i]、a[i] = v、a.len()、a.swap(i, j)。Vec のみ a.push(v); 、a.pop();、let x = a.remove(i); も使用できる。pop の戻り値は使用できない|
|二次元配列|[[1,2],[3,4]]、[[0; 5]; 3]、vec![vec![0; w]; h]。全行同じ列数で 1 列以上。a[r][c] の読み書き、a.len() と a[r].len() に対応。行の取り出しや行単位の変更、配列全体の再代入は未対応|
|出力|println!()、println!("値 = {}", x)、println!("{:?}", a)。複数の位置引数を順に置換|

## 参照、構造体、コレクション

「参照・構造体とコレクション」サンプルはキューから整数を取り出し、訪問数を集計します。

|機能|対応する使い方|
|---|---|
|参照引数|整数、bool、整数の Vec とスライス。例は fn inc(x: &mut i32) { *x += 1; }、fn update(a: &mut [i32]) { a[0] += 1; }。呼び出し時は &変数、&mut 変数 を明示。受け取った参照引数はその名前で次の関数へ渡せる。スライスは長さ固定。可変参照を含む同じ変数の重複指定を拒否。呼び出し中は引数の値を記録し、復帰時に変更分を呼び出し元に反映|
|構造体|トップレベルで struct Visit { id: i32, count: i32 } のように 1 ～ 64 個の名前付き整数フィールドを宣言。let mut item = Visit { id: 1, count: 0 }; item.count += 1; のように初期化・読み書きする。構造体型を通常の関数に値渡しする操作は対象外|
|HashMap|let mut m = HashMap::new(); で整数キーと整数値の表を作成。最大 512 組。m.insert(k,v);、m[&k]、*m.get(&k).unwrap()、m.contains_key(&k)、m.remove(&k);、m.remove(&k).unwrap()、len、is_empty。履歴にはキーと値の順に交互に格納|
|VecDeque|let mut q = VecDeque::new(); で作成。整数 1,024 個まで。push_front、push_back、pop_front、pop_back、front、back、len、is_empty、添字アクセス。取り出した整数を使うときは q.pop_front().unwrap() または while let Some(x) = q.pop_front() { … }。pop_back も同様。空の取り出しに unwrap を使うと診断を表示|
|BinaryHeap|整数の最大ヒープ。BinaryHeap::new()、push、pop、pop().unwrap()、*h.peek().unwrap()、while let Some(x) = h.pop()、len、is_empty。空の unwrap は診断。内部のヒープ配列を木で描画|
|HashSet|整数の集合。HashSet::new()、insert(x)、remove(&x)、contains(&x)、len、is_empty。挿入と削除は変更があれば true。表示順は挿入順。ヒープと集合はそれぞれ 1,024 要素まで|
|タプル|1 ～ 64 個の整数のローカル変数。let mut pair = (2,3)、pair.0、pair.1 += 1、let (x,y) = pair。入れ子やタプル型の引数・戻り値は対象外|
|イテレータ|整数配列・Vec・VecDeque の for、&a、iter()、into_iter()、copied()、cloned()、rev()、末尾の enumerate() と (i,x) の束縛。iter().sum::<i32>()、iter().count() に対応。要素は整数値として扱い、反復中の変更は想定しない|
|use|標準入力用の std::io、proconio::input、proconio::marker の一部。std::collections の HashMap、VecDeque、BinaryHeap、HashSet。これらを波括弧でまとめてもよい。外部モジュールのロードは行わない|

### 文字列・スライス・構造体配列と反復

[サンプル](../examples/pipeline.rs) の出力は `点列 2 [8, 16]` です。

- 文字と文字列のリテラル、String::new、String::from、文字・文字列・整数の to_string、文字の push と文字列の push_str。長さは UTF-8 のバイト数で、文字列は 32 KiB まで。chars().count() と for c in s.chars() は Unicode スカラー値単位です。
- 整数列と文字列の範囲を `&a[1..3]` や `&a[1..=3]` で切り出します。文字列では UTF-8 の境界を指定してください。切り出した値はコピーで、元の更新は反映しません。整数列は to_vec も使えます。
- 同じ型の構造体を列挙した配列や vec! を表として記録します。整数フィールドを `points[i].x` で読み書きできます。
- 整数列の反復に、引数 1 個のインラインクロージャを受ける filter と map を連結できます。例は `xs.iter().copied().filter(|&x| x > 0).map(|x| x * scale).collect::<Vec<i32>>()` です。終端は collect、sum、count です。

一般の参照のローカル変数や返却、可変部分スライス、一般の Option、変数に格納したクロージャ、任意のイテレータ連鎖、所有権とライフタイムの検査、任意の標準ライブラリは対象外です。構造体とコレクションは描画のために整数配列へ変換するため、デバッグ出力や変数欄には内部の配列が表示されます。

### 構造体メソッドと列挙型

[methods.rs](../examples/methods.rs) は整数カウンターの更新と読み出し、列挙型による分岐、文字列の参照渡しを組み合わせます。

- 関数の型パラメータは 1 ～ 4 個を整数として解釈します。例は `fn larger<T: Ord>(x: T, y: T) -> T` です。型引数を明示する呼び出しや where 句は対象外です。Copy、Ord、PartialOrd、Eq、PartialEq を指定できますが、トレイト解決は行いません。
- 整数フィールドの構造体に対し、通常の impl 内で &self または &mut self を受けるメソッドを定義できます。変数に対して呼び出し、メソッド内の self.value などを読み書きします。実行履歴では内部関数名とフィールドの添字に展開されます。関連関数、ジェネリック impl、メソッド連鎖は対象外です。
- 値や判別値の指定がない列挙子を `Mode::Double` のように修飾して、代入・比較・match に使えます。実行器は宣言順に内部整数を割り当てます。異なる列挙型の混用や網羅性を検査しません。
- String と char の参照引数にも対応します。可変参照の変更は復帰時に呼び出し元へ反映します。

## 所有権と反復子

- 通常の Vec・文字列の変数を `let owner = data;` の形で束縛すると、元の名前を移動済みとして以後の参照と更新を拒否します。複製は `data.clone()` です。固定長の整数配列はコピーします。
- 関数に `&v` や `&mut v` を渡すと、呼び出し時に参照元と可変性を記録します。先に可変借用した変数を後続引数で読んだり、借用中に別の引数で更新したりするとエラーになります。
- 配列の反復では `skip(1).step_by(2).take(3)` のように整数リテラルを指定できます。刻み幅は 1 以上です。rev と組み合わせた順序も反映します。map・filter がある場合、これらの指定は最初のクロージャの前に置きます。
- 整数の match に `1 | 2`、`3..=5` などを使用できます。println! と vec! の式でも列挙子、self のフィールド、同じ構造体のメソッド呼び出しを使えます。

## Rust との違い

- syn が Rust の構文を読み、実行された文と式を評価器が解釈する。到達しない枝の未対応処理を静的に全件検出する機能はない。構文エラーの詳細には syn の英語メッセージを含む。
- rustc の型推論・型検査は行わない。型注釈や整数サフィックスで値域は変わらない。整数は JSON と JavaScript で正確に扱える ±9,007,199,254,740,991 以内。除算はゼロ方向に切り捨てる。負の範囲上限は許容し、負の添字はエラー。
- 上記の直接束縛を除き、値渡し引数や代入などはコピー中心の教育用モデル。ライフタイムの静的解析、すべての移動や型の区別は再現しない。空配列の型推論も不要。同じスコープの再宣言には対応しない。
- println! は {} と {:?} だけを扱い、配列はいずれも角括弧で表示する。書式指定、キャプチャや波括弧のエスケープは対象外。
- 一般のジェネリック関数、関数内の関数定義、任意のイテレータ、代入や引数内の if 式、型の異なる要素を持つタプル、浮動小数点数、三次元以上の配列、任意マクロ、外部クレート、ファイル・通信・プロセス操作には対応しない。
- 実行中のエラーでは記録済みステップまで戻れる。構文解析に失敗した場合や実行プロセスが停止した場合は履歴が残らない。位置は 1 始まり。Unicode の補助平面文字を含む行ではエディタの列位置とずれる場合がある。

### 条件付きの反復と値の変換

- 整数列の反復で `xs.iter().any(|&x| x > 0)`、`all`、`xs.iter().copied().find(|&x| x > 2)` を使えます。条件は bool を返します。結果が決まった時点で読み取りを止めます。find は整数を包む Option を返します。添字付きの反復は対象外です。
- 整数を持つ Option / Result の `map` は整数を返すクロージャを、`and_then` は同じ種類の Option / Result を返すクロージャを受け取ります。Result の `map_err` は Err の中身だけを変換します。例は `Some(3).map(|x| x + 1).and_then(|x| Some(x * 2)).unwrap()` です。いずれも引数 1 個のインライン式を使います。
- `let b = Point { x: 7, ..a };` で同じ型の構造体変数 a から省略した整数フィールドをコピーします。

### 整数型パラメータと再帰的な構造体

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

入力 32 KiB、識別子 80 バイト、括弧などの入れ子 32 段、配列 1,024 要素（二次元では行数 × 列数）、main を除く呼び出しの深さ 32 段、60,000 イベント。評価時はイベント発行ごとに 2 秒の上限を確認し、親プロセスは 5 秒を超える子プロセスを停止する。関数の引数・戻り値、配列の作成・全体代入、出力、依存関係の入力元と式に合計 4 MiB の記録予算（整数 1 個を 16 バイトで換算）を設ける。単一出力の置換途中にも長さ制限がある。これらはデータ量の制限であり、OS のプロセスメモリ総量を固定するものではない。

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
- `Chars` は文字、`Bytes` は UTF-8 バイトに分けます。配列図には数値が表示されます。`Chars` の添字読み出しでは `s[i] == 'あ'` のように比較できます。

### 制限と保存

入力は実行前に用意し、毎回先頭から読みます。UTF-8 で 32 KiB まで、整数は既存の正確に扱える範囲、配列・長方形の行列は合計 1,024 要素までです。浮動小数点数、可変長の行が混在する行列、任意のイテレータ連鎖、対話式の入力待ち、外部クレートの実行には対応していません。

標準入力はサンプル別の下書きに含まれます。履歴 JSON にも保存されるため、共有前に内容を確認してください。古い JSON は空の標準入力で再検証します。
