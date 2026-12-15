fn main() {
    // 999 は到達不能。辺の重みは正、経路長は 999 未満
    let mut dist = [
        [0, 3, 999, 7],
        [8, 0, 2, 999],
        [5, 999, 0, 1],
        [2, 999, 999, 0],
    ];
    for via in 0..dist.len() {
        for i in 0..dist.len() {
            for j in 0..dist.len() {
                let mut best = dist[i][j];
                let alt = dist[i][via] + dist[via][j];
                if alt < best { best = alt; }
                dist[i][j] = best;
            }
        }
    }
    println!("全点対最短距離 = {:?}", dist);
}
