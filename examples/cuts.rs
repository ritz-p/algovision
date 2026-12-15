fn main() {
    let edge = [[0,1,1,0,0,0],[1,0,1,0,0,0],[1,1,0,1,0,0],[0,0,1,0,1,1],[0,0,0,1,0,0],[0,0,0,1,0,0]];
    let n = edge.len();
    let mut order = vec![-1;n];
    let mut low = vec![-1;n];
    let mut parent = vec![-1;n];
    let mut next = vec![0;n];
    let mut children = vec![0;n];
    let mut cut = vec![0;n];
    let mut bridges = vec![];
    let mut clock = 0;
    for root in 0..n {
        if order[root] < 0 {
            let mut u = root;
            while u >= 0 {
                if order[u] < 0 {
                    order[u] = clock;
                    low[u] = clock;
                    clock += 1;
                }
                if next[u] < n {
                    let v = next[u];
                    next[u] += 1;
                    if edge[u][v] == 1 && v != parent[u] {
                        if order[v] < 0 {
                            parent[v] = u;
                            children[u] += 1;
                            u = v;
                        } else if order[v] < low[u] {
                            low[u] = order[v];
                        }
                    }
                } else {
                    // 子から戻るとき、親を通らずに戻れる範囲を伝える
                    let p = parent[u];
                    if p >= 0 {
                        if low[u] > order[p] {
                            bridges.push(p);
                            bridges.push(u);
                        }
                        if parent[p] >= 0 && low[u] >= order[p] { cut[p] = 1; }
                        if low[u] < low[p] { low[p] = low[u]; }
                    } else if children[u] > 1 { cut[u] = 1; }
                    u = p;
                }
            }
        }
    }
    println!("橋の端点 {:?}　関節点 {:?}", bridges, cut);
}
