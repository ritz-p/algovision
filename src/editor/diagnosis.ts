// Keep the original diagnostic intact; the suggestion is optional.
export function diagnosis(message: string) {
  if (/8,?192|60,?000|履歴.*上限|履歴.*MiB|トレース.*上限/.test(message))
    return {
      large: true,
      help: "通常実行は配列8,192要素、6万ステップまでです。大規模実行の軽量履歴では整数・bool の繰り返し配列を250万要素まで扱えます。例　let dp = vec![0; 1_000_001];",
    };
  const hints: [RegExp, string][] = [
    [
      /要素型|タプルにはスカラー|整数が必要/,
      "要素の型を揃えてください。例　let mut rows: Vec<Vec<usize>> = Vec::new(); rows.push(vec![1, 2]);",
    ],
    [
      /移動済み/,
      "移動前の値を後でも使う場合は複製してください。例　let b = a.clone();",
    ],
    [
      /変数名を指定/,
      "途中の値に名前を付けてください。例　let row = a[i].clone(); let n = row.len();",
    ],
    [
      /2,500,000/,
      "必要な行だけ残すと使用量を減らせます。例　let mut dp = vec![vec![0; w]; 2];",
    ],
    [
      /文字境界|UTF-8|String は整数|文字列.*境界/,
      "文字列の範囲はバイト位置です。文字単位で扱う例　let a: Vec<char> = s.chars().collect();",
    ],
    [
      /添字|配列の範囲外|行の範囲外/,
      '長さ n の添字は 0 から n−1 までです。例　for i in 0..a.len() { println!("{}", a[i]); }',
    ],
    [
      /ゼロ除算|0 で|ゼロで/,
      '割る数が 0 になる経路を確認してください。例　if b != 0 { println!("{}", a / b); }',
    ],
    [
      /入力.*不足|入力.*足り|標準入力|読み取れ/,
      "入力欄の先頭の件数と値の数を確認してください。例　n: usize, a: [i64; n] なら 3 10 20 30",
    ],
    [
      /借用|参照中/,
      "参照を使い終える位置を確認してください。例　整数の先頭要素をコピーするには let x = a[0];",
    ],
    [
      /変更でき|可変|mut が/,
      "変更する変数の宣言を確認してください。例　let mut ans = 0;",
    ],
    [
      /未対応|対応してい|サポート/,
      "複雑な式を中間変数とループに分けてください。例　let mut sum = 0; for x in a { sum += x; }",
    ],
  ];
  return {
    large: false,
    help: hints.find(([pattern]) => pattern.test(message))?.[1],
  };
}

export function markerMessage(message: string) {
  const help = diagnosis(message).help;
  return help ? message + "\n" + help : message;
}
