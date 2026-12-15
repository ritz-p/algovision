use std::collections::VecDeque;
fn main() {
    // 辺なしは -1、辺の重みは 0 または 1
    let edge = [[-1,1,0,-1,-1], [1,-1,0,1,-1], [0,0,-1,1,1], [-1,1,1,-1,0], [-1,-1,1,0,-1]];
    let n = edge.len();
    let mut dist = vec![-1;n];
    let mut queue = VecDeque::new();
    dist[0] = 0;
    queue.push_back(0);
    while let Some(u) = queue.pop_front() {
        for v in 0..n {
            let w = edge[u][v];
            if w >= 0 && (dist[v] < 0 || dist[u] + w < dist[v]) {
                dist[v] = dist[u] + w;
                if w == 0 { queue.push_front(v); }
                else { queue.push_back(v); }
            }
        }
    }
    println!("最短距離 {:?}", dist);
}
