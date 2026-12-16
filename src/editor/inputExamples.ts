const stdin = "5\n5 3 8 1 2\n";
const sort = `    for i in 0..n {
        for j in 0..n - i - 1 {
            if a[j] > a[j + 1] {
                a.swap(j, j + 1);
            }
        }
    }
    println!("{:?}", a);
}
`;
export const inputExamples = [
  {
    title: "read_line",
    stdin,
    source:
      `use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let n: usize = line.trim().parse().unwrap();
    line.clear();
    io::stdin().read_line(&mut line).unwrap();
    let mut a: Vec<i32> = line.split_whitespace()
        .map(|x| x.parse().unwrap()).collect();

` + sort,
  },
  {
    title: "read_to_string",
    stdin,
    source:
      `use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it = buf.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut a: Vec<i32> = (0..n)
        .map(|_| it.next().unwrap().parse::<i32>().unwrap())
        .collect();

` + sort,
  },
  {
    title: "proconio",
    stdin,
    source:
      `use proconio::input;

fn main() {
    input! {
        n: usize,
        mut a: [i32; n],
    }

` + sort,
  },
];
export const labExamples = [
  {
    title: "行ごとの読み込み",
    stdin: "12\n5\n8\n",
    source: `use std::io::{self, BufRead};

fn main() {
    let mut total = 0;
    for line in io::stdin().lock().lines() {
        let s = line.unwrap();
        let n: i32 = s.parse().unwrap();
        total += n;
    }
    println!("{}", total);
}
`,
  },
  {
    title: "辺リストと木",
    stdin: "6 5\n1 2\n1 3\n2 4\n2 5\n3 6\n",
    source: `use proconio::{input, marker::Usize1};

fn main() {
    input! { n: usize, m: usize }
    let mut degree = vec![0; n];
    for _ in 0..m {
        input! { a: Usize1, b: Usize1 }
        degree[a] += 1;
        degree[b] += 1;
    }
    println!("{:?}", degree);
}
`,
  },
  {
    title: "可変長配列",
    stdin: "3\n2 7 4\n0\n3 1 2 3\n",
    source: `use proconio::input;

fn main() {
    input! { n: usize, rows: [[i32]; n] }
    for i in 0..n {
        let mut total = 0;
        for j in 0..rows[i].len() {
            total += rows[i][j];
        }
        println!("{}", total);
    }
}
`,
  },
  {
    title: "文字列配列",
    stdin: "3\n東京\n大阪\n札幌\n",
    source: `use proconio::input;

fn main() {
    input! { n: usize, cities: [String; n] }
    for i in 0..n {
        println!("{}", cities[i]);
    }
}
`,
  },
];
