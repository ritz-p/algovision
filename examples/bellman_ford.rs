fn main() {
    // 有向グラフ。0 は辺なし。負の重みも扱う。
    let edges = [
        [0, 4, 7, 0, 0, 0],
        [0, 0, 0, 3, 0, 0],
        [0,-5, 0, 0, 2, 0],
        [0, 0, 0, 0, 1, 5],
        [0, 0, 0, 0, 0,-2],
        [0, 0, 0, 0, 0, 0],
    ];
    let n = edges.len();
    let goal = n - 1;
    let mut dist = vec![0; n];
    let mut reached = vec![0; n];
    let mut prev = vec![0; n];
    reached[0] = 1;
    // 最後の周でも更新される場合は到達可能な負閉路がある
    let mut negative = false;
    for pass in 0..n {
        for u in 0..n {
            if reached[u] == 1 {
                for v in 0..n {
                    let w = edges[u][v];
                    if w != 0 {
                        let next = dist[u] + w;
                        if reached[v] == 0 || next < dist[v] {
                            dist[v] = next;
                            reached[v] = 1;
                            prev[v] = u;
                            if pass == n - 1 { negative = true; }
                        }
                    }
                }
            }
        }
    }
    let mut path = vec![];
    if negative {
        println!("負閉路を検出");
    } else if reached[goal] == 0 {
        println!("到達不能");
    } else {
        let mut node = goal;
        while node != 0 {
            path.push(node);
            node = prev[node];
        }
        path.push(0);
        println!("最短距離 = {}", dist[goal]);
    }
}
