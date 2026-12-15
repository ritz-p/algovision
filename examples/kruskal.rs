fn main() {
    // 正の重みを持つ無向グラフ。0 は辺なし
    let graph = [
        [0, 2, 1, 0, 0],
        [2, 0, 3, 4, 0],
        [1, 3, 0, 5, 6],
        [0, 4, 5, 0, 2],
        [0, 0, 6, 2, 0],
    ];
    let n = graph.len();
    let mut parent = vec![];
    for i in 0..n { parent.push(i); }
    let mut used = vec![0; n*n];
    let mut chosen = vec![];
    let mut total = 0;
    let mut more = true;
    while more && chosen.len()+1 < n {
        let mut u = 0;
        let mut v = 0;
        let mut weight = 0;
        for i in 0..n {
            for j in i+1..n {
                let cost = graph[i][j];
                if cost > 0 && used[i*n+j] == 0 && (weight == 0 || cost < weight) {
                    u = i;
                    v = j;
                    weight = cost;
                }
            }
        }
        if weight == 0 {
            more = false;
        } else {
            used[u*n+v] = 1;
            let mut a = u;
            let mut b = v;
            while a != parent[a] { a = parent[a]; }
            while b != parent[b] { b = parent[b]; }
            if a != b {
                parent[b] = a;
                chosen.push(u * n + v);
                total += weight;
            }
        }
    }
    if chosen.len()+1 < n { println!("非連結グラフ"); }
    println!("最小全域森の重み = {}", total);
}
