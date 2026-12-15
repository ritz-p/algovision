fn main() {
    // 連結済みの頂点と未接続の頂点の間で最も軽い辺を選ぶ
    let edges = [
        [0,2,4,0,0,0,0],
        [2,0,0,2,7,0,0],
        [4,0,0,0,1,3,0],
        [0,2,0,0,0,0,8],
        [0,7,1,0,0,0,2],
        [0,0,3,0,0,0,5],
        [0,0,0,8,2,5,0],
    ];
    let n = edges.len();
    let mut seen = vec![0; n];
    let mut parent = vec![0; n];
    let mut total = 0;
    let mut count = 1;
    seen[0] = 1;
    for step in 1..n {
        let mut best = 0;
        let mut a = 0;
        let mut b = 0;
        for u in 0..n {
            for v in 0..n {
                let w = edges[u][v];
                if seen[u] == 1 && seen[v] == 0 && w != 0 {
                    if best == 0 || w < best {
                        best = w;
                        a = u;
                        b = v;
                    }
                }
            }
        }
        if best != 0 {
            parent[b] = a;
            seen[b] = 1;
            total = total + best;
            count += 1;
        }
    }
    if count == n {
        println!("最小全域木の重み = {}", total);
    } else {
        println!("非連結のため全域木なし");
    }
}
