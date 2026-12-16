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
