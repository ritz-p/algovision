fn main() {
    let edges = [
        [0, 2, 1, 0, 0, 0],
        [0, 0, 0, 2, 4, 0],
        [0, 0, 0, 1, 0, 0],
        [0, 0, 0, 0, 0, 3],
        [0, 0, 0, 0, 0, 1],
        [0, 0, 0, 0, 0, 0],
    ];
    let h = [3, 2, 2, 2, 1, 0];
    let n = h.len();
    let width = 2;
    let mut keep = vec![0];
    let mut dist = vec![-1; n];
    dist[0] = 0;
    let mut prev = vec![-1; n];
    let mut path = vec![];
    for depth in 0..n {
        let mut next = vec![];
        for j in 0..keep.len() {
            let u = keep[j];
            for v in 0..n {
                if edges[u][v] == 0 {
                    continue;
                }
                let d = dist[u] + edges[u][v];
                if dist[v] < 0 {
                    next.push(v);
                }
                if dist[v] < 0 || dist[v] > d {
                    dist[v] = d;
                    prev[v] = u;
                }
            }
        }
        while keep.len() > 0 {
            keep.pop();
        }
        while keep.len() < width && next.len() > 0 {
            let mut best = 0;
            for i in 1..next.len() {
                let a = next[i];
                let b = next[best];
                if dist[a] + h[a] < dist[b] + h[b] {
                    best = i;
                }
            }
            let chosen = next.remove(best);
            keep.push(chosen);
            if chosen == n - 1 {
                let mut v = chosen;
                while v >= 0 {
                    path.push(v);
                    v = prev[v];
                }
                break;
            }
        }
        if path.len() > 0 || keep.len() == 0 {
            break;
        }
    }
    println!("経路（逆順） {:?}", path);
}
