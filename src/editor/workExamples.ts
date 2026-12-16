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
  {
    title: "最小ヒープで Dijkstra",
    stdin: "5 6\n1 2 6\n1 3 2\n2 3 1\n2 4 3\n3 5 8\n4 5 1\n",
    source: `use std::cmp::Reverse;
use std::collections::BinaryHeap;
use proconio::{input, marker::Usize1};
fn main() {
    input! { n: usize, m: usize, edges: [(Usize1,Usize1,usize);m] }
    let mut g = vec![vec![]; n];
    for &(a,b,w) in &edges {
        g[a].push((b,w));
        g[b].push((a,w));
    }
    let mut dist = vec![1000000000; n];
    let mut pq = BinaryHeap::new();
    dist[0] = 0;
    pq.push(Reverse((0,0)));
    while let Some(Reverse((d,u))) = pq.pop() {
        if dist[u] < d { continue; }
        for &(to,cost) in &g[u] {
            if dist[to] > d + cost {
                dist[to] = d + cost;
                pq.push(Reverse((dist[to], to)));
            }
        }
    }
    println!("{:?}", dist);
}`,
  },
  {
    title: "構造体で Union-Find",
    stdin: "",
    source: `struct UnionFind { parent: Vec<usize>, size: Vec<usize> }
impl UnionFind {
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    fn unite(&mut self, a: usize, b: usize) {
        let x = self.find(a);
        let y = self.find(b);
        if x != y {
            self.parent[y] = x;
            self.size[x] += self.size[y];
        }
    }
}
fn main() {
    let mut uf = UnionFind { parent: vec![0, 1, 2, 3], size: vec![1; 4] };
    uf.unite(0, 1);
    uf.unite(2, 3);
    uf.unite(0, 2);
    let root = uf.find(3);
    println!("{} {:?}", root, uf.parent);
}`,
  },
  {
    title: "構造体で BIT",
    stdin: "",
    source: `struct Fenwick { bit: Vec<usize> }
impl Fenwick {
    fn add(&mut self, mut i: usize, x: usize) {
        while i < self.bit.len() {
            self.bit[i] += x;
            i += i & i.wrapping_neg();
        }
    }
    fn sum(&self, mut i: usize) -> usize {
        let mut s = 0;
        while i > 0 {
            s += self.bit[i];
            i -= i & i.wrapping_neg();
        }
        s
    }
}
fn main() {
    let mut f = Fenwick { bit: vec![0; 9] };
    f.add(3, 6);
    f.add(5, 4);
    let answer = f.sum(6);
    println!("{}", answer);
}`,
  },
  {
    title: "構造体でセグメント木",
    stdin: "",
    source: `struct SegTree { tree: Vec<usize> }
impl SegTree {
    fn update(&mut self, mut i: usize, value: usize) {
        i += 8;
        self.tree[i] = value;
        while i > 1 {
            i /= 2;
            self.tree[i] = self.tree[2*i] + self.tree[2*i+1];
        }
    }
    fn sum(&self, mut l: usize, mut r: usize) -> usize {
        l += 8;
        r += 8;
        let mut s = 0;
        while l < r {
            if l % 2 == 1 { s += self.tree[l]; l += 1; }
            if r % 2 == 1 { r -= 1; s += self.tree[r]; }
            l /= 2;
            r /= 2;
        }
        s
    }
}
fn main() {
    let mut seg = SegTree { tree: vec![0; 16] };
    seg.update(2, 6);
    seg.update(4, 4);
    let answer = seg.sum(1, 6);
    println!("{}", answer);
}`,
  },
  {
    title: "Chars と累積和",
    stdin: "5\n10101\n",
    source: `use proconio::{input, marker::Chars};
fn main() {
    input! { n: usize, s: Chars }
    let mut d = vec![0; n+1];
    for i in 0..n {
        let add = if s[i] == '1' { 1 } else { 0 };
        d[i+1] = d[i] + add;
    }
    let m = d[n];
    let mut res = 0;
    for i in m..=n {
        res = res.max(d[i] - d[i-m]);
    }
    println!("{}", res);
}`,
  },
];
