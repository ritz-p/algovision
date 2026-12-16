fn main() {
    let edges = [[0, 5, 6, 9], [0, 0, 1, 3], [0, 1, 0, 2], [0, 0, 0, 0]];
    let n = edges.len();
    let mut parent = vec![-1; n];
    let mut best = vec![-1; n];
    let mut ans = -1;
    let mut count = 1;
    for i in 1..n {
        count *= n;
    }
    for mask in 0..count {
        let mut code = mask;
        let mut sum = 0;
        let mut valid = true;
        for v in 1..n {
            let u = code % n;
            code /= n;
            if edges[u][v] == 0 {
                valid = false;
                break;
            }
            parent[v] = u;
            sum += edges[u][v];
        }
        if !valid {
            continue;
        }
        for v in 1..n {
            let mut u = v;
            for j in 0..n {
                if u == 0 {
                    break;
                }
                u = parent[u];
            }
            if u != 0 {
                valid = false;
                break;
            }
        }
        if valid && (ans < 0 || sum < ans) {
            ans = sum;
            for i in 1..n {
                best[i] = parent[i];
            }
        }
    }
    println!("最小費用 {} / 親 {:?}", ans, best);
}
