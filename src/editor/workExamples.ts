const graph = "7 8\n1 2\n1 3\n2 4\n2 5\n3 6\n4 7\n5 6\n6 7\n";
const search = `use proconio::{input,marker::Usize1};
fn main() {
    input! { n: usize, m: usize }
    let mut g = vec![vec![]; n];
    for _ in 0..m {
        input! { a: Usize1, b: Usize1 }
        g[a].push(b);
        g[b].push(a);
    }
    let mut q = vec![0usize];
    let mut seen = vec![0; n];
    seen[0] = 1;
    while !q.is_empty() {
        let u = q.remove(0);
        println!("{}", u+1);
        for &v in &g[u] {
            if seen[v] == 0 {
                seen[v] = 1;
                q.push(v);
            }
        }
    }
}
`;
export const workExamples = [
  { title: "隣接リストと BFS", stdin: graph, source: search },
  {
    title: "隣接リストと DFS",
    stdin: graph,
    source: search
      .replace("q.remove(0)", "q.remove(q.len()-1)")
      .replace("    seen[0] = 1;", "")
      .replace(
        "        println!",
        "        if seen[u] == 1 { continue; }\n        seen[u] = 1;\n        println!",
      )
      .replace("                seen[v] = 1;\n", ""),
  },
  {
    title: "重み付き Dijkstra",
    stdin: "5 6\n1 2 6\n1 3 2\n2 3 1\n2 4 3\n3 5 8\n4 5 1\n",
    source: `use proconio::{input,marker::Usize1};
fn main() {
    input! { n: usize, m: usize }
    let mut weight = vec![vec![0; n]; n];
    for _ in 0..m {
        input! { a: Usize1, b: Usize1, w: i64 }
        weight[a][b] = w;
        weight[b][a] = w;
    }
    let mut dist = vec![1000000000; n];
    let mut used = vec![0; n];
    dist[0] = 0;
    for _ in 0..n {
        let mut best = n;
        for i in 0..n {
            if used[i] == 0 && (best == n || dist[i] < dist[best]) {
                best = i;
            }
        }
        let u = best;
        used[u] = 1;
        for v in 0..n {
            if weight[u][v] > 0 && dist[u] + weight[u][v] < dist[v] {
                dist[v] = dist[u] + weight[u][v];
            }
        }
    }
    println!("{:?}",dist);
}
`,
  },
  {
    title: "迷路の盤面",
    stdin: "5 8\nS..##...\n.#...#..\n...#....\n##.###..\n......G.\n",
    source: `use proconio::{input,marker::Chars};
fn main() {
    input! { h: usize, w: usize, board: [Chars; h] }
    let mut walls = 0;
    for r in 0..h {
        for c in 0..w {
            if board[r][c] == '#' { walls += 1; }
        }
    }
    println!("{}",walls);
}
`,
  },
  {
    title: "段差のある DP",
    stdin: "10\n",
    source: `use proconio::input;
fn main() {
    input! { n: usize }
    let mut ways = vec![0; n+1];
    ways[0] = 1;
    for i in 1..=n {
        if i >= 3 {
            ways[i] = ways[i-1] + ways[i-3];
        } else {
            ways[i] = 1;
        }
    }
    println!("{}", ways[n]);
}
`,
  },
  {
    title: "zip と enumerate",
    stdin: "4\n2 4 6 8\n5 4 3 2\n",
    source: `use proconio::input;
fn main() {
    input! { n: usize, a: [i32;n], b: [i32;n] }
    let sums: Vec<i32> = a.iter().zip(&b)
        .map(|(&x,&y)| x+y).collect();
    for (i, &x) in sums.iter().enumerate() {
        println!("{} {}",i,x);
    }
}
`,
  },
];
