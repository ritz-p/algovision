fn main() {
    let edges = [
        [0, 1, 1, 0, 0, 0],
        [1, 0, 0, 1, 1, 0],
        [1, 0, 0, 0, 0, 1],
        [0, 1, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0],
        [0, 0, 1, 0, 0, 0],
    ];
    let n = edges.len();
    let mut start = 0;
    let mut dist = vec![-1; n];
    let mut prev = vec![-1; n];
    let mut path = vec![];
    for pass in 0..2 {
        for i in 0..n {
            dist[i] = -1;
            prev[i] = -1;
        }
        let mut queue = vec![start];
        dist[start] = 0;
        while queue.len() > 0 {
            let u = queue.remove(0);
            start = u;
            for v in 0..n {
                if edges[u][v] > 0 && dist[v] < 0 {
                    dist[v] = dist[u] + 1;
                    prev[v] = u;
                    queue.push(v);
                }
            }
        }
    }
    let mut node = start;
    while node >= 0 {
        path.push(node);
        node = prev[node];
    }
    println!("直径 {} / {:?}", dist[start], path);
}
