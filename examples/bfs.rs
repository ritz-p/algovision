// @viz graph edges current=u seen=seen frontier=q path=path
fn main() {
    let edges = [
        [0,1,1,0,0,0,0],
        [1,0,0,1,1,0,0],
        [1,0,0,0,0,1,0],
        [0,1,0,0,0,0,0],
        [0,1,0,0,0,0,1],
        [0,0,1,0,0,0,1],
        [0,0,0,0,1,1,0],
    ];
    let goal = 6;
    let mut seen = vec![0; edges.len()];
    let mut prev = vec![0; edges.len()];
    let mut q = vec![0];
    seen[0] = 1;
    while q.len() > 0 && seen[goal] == 0 {
        let u = q.remove(0);
        for v in 0..edges.len() {
            if edges[u][v] != 0 && seen[v] == 0 {
                seen[v] = 1;
                prev[v] = u;
                q.push(v);
            }
        }
    }
    // ゴールからスタートまで経路を復元
    let mut path = vec![];
    if seen[goal] == 1 {
        let mut node = goal;
        while node != 0 {
            path.push(node);
            node = prev[node];
        }
        path.push(0);
    }
    println!("{:?}", path);
}
