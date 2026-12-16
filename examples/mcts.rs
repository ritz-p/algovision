fn main() {
    let reward = [1, 0, 1, 0, 1, 1, 1, 0];
    let n = reward.len();
    let mut visits = vec![0; 2 * n];
    let mut wins = vec![0; 2 * n];
    let mut seed = 13;
    let mut path = vec![];
    for trial in 0..32 {
        while path.len() > 0 {
            path.pop();
        }
        let mut u = 1;
        path.push(u);
        while u < n {
            let a = u * 2;
            let b = a + 1;
            if visits[a] == 0 {
                u = a;
            } else if visits[b] == 0 {
                u = b;
            } else {
                // 探索ボーナスは親の訪問数に比例し、子の訪問数で減衰
                let l = wins[a] * 100 / visits[a] + visits[u] * 10 / (visits[a] + 1);
                let r = wins[b] * 100 / visits[b] + visits[u] * 10 / (visits[b] + 1);
                u = a;
                if r > l {
                    u = b;
                }
            }
            path.push(u);
            if visits[u] == 0 {
                break;
            }
        }
        let mut leaf = u;
        while leaf < n {
            seed = (seed * 73 + 19) % 997;
            leaf = 2 * leaf + seed % 2;
        }
        let value = reward[leaf - n];
        for k in 0..path.len() {
            let v = path[path.len() - 1 - k];
            visits[v] += 1;
            wins[v] += value;
        }
    }
    let mut best = 2;
    if visits[3] > visits[2] {
        best = 3;
    }
    println!("試行 {} / 推奨 {}", visits[1], best);
}
