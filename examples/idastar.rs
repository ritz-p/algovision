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
    let mut bound = h[0];
    let mut limits = vec![];
    let mut path = vec![];
    let mut costs = vec![];
    let mut ans = -1;
    while ans < 0 {
        limits.push(bound);
        let mut next = -1;
        path.push(0);
        costs.push(0);
        let mut pos = vec![0];
        while path.len() > 0 {
            let i = path.len() - 1;
            let u = path[i];
            let f = costs[i] + h[u];
            if f > bound {
                if next < 0 || f < next {
                    next = f;
                }
            } else if u == n - 1 {
                ans = costs[i];
                break;
            } else if pos[i] < n {
                let v = pos[i];
                pos[i] += 1;
                if edges[u][v] == 0 {
                    continue;
                }
                let mut seen = false;
                for j in 0..path.len() {
                    if path[j] == v {
                        seen = true;
                    }
                }
                if !seen {
                    path.push(v);
                    costs.push(costs[i] + edges[u][v]);
                    pos.push(0);
                }
                continue;
            }
            path.pop();
            pos.pop();
            costs.pop();
        }
        if next < 0 || ans >= 0 {
            break;
        }
        bound = next;
    }
    println!("費用 {} / 閾値 {:?}", ans, limits);
}
