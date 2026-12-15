fn main() {
    // 各行に隣接する頂点を並べ、空欄は -1 で埋める
    let adj = [[1, 2], [3, 4], [4, -1], [5, -1], [5, -1], [-1, -1]];
    let mut seen = vec![0; adj.len()];
    let mut todo = vec![0];
    let mut first = 0;
    let mut order = vec![];
    seen[0] = 1;
    while first < todo.len() {
        let u = todo[first];
        first += 1;
        order.push(u);
        for k in 0..2 {
            let v = adj[u][k];
            if v >= 0 && seen[v] == 0 {
                seen[v] = 1;
                todo.push(v);
            }
        }
    }
    println!("{:?}", order);
}
