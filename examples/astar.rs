fn main() {
    // 正の重みを持つグラフ。0 は辺なし。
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
    let goal = n - 1;
    // ゴールへの推定距離。重みを変更したら下界を再確認する。
    let estimate = [6, 6, 3, 7, 2, 4, 0];
    let mut dist = vec![-1; n];
    let mut seen = vec![0; n];
    let mut prev = vec![0; n];
    let mut open = vec![0];
    dist[0] = 0;

    while open.len() > 0 && seen[goal] == 0 {
        // 候補から g + h が最小の頂点を選ぶ
        let mut best = 0;
        for k in 1..open.len() {
            let a = open[k];
            let b = open[best];
            if dist[a] + estimate[a] < dist[b] + estimate[b] {
                best = k;
            }
        }
        let u = open.remove(best);
        seen[u] = 1;
        if u != goal {
            for v in 0..n {
                let cost = edges[u][v];
                if cost > 0 && seen[v] == 0 {
                    let next = dist[u] + cost;
                    if dist[v] < 0 || next < dist[v] {
                        if dist[v] < 0 { open.push(v); }
                        dist[v] = next;
                        prev[v] = u;
                    }
                }
            }
        }
    }

    let mut path = vec![];
    if seen[goal] == 1 {
        let mut node = goal;
        while node != 0 {
            path.push(node);
            node = prev[node];
        }
        path.push(0);
    }
    println!("最短距離 = {}", dist[goal]);
}
