fn main() {
    let cost = [[0, 3, 6, 9], [3, 0, 1, 4], [6, 1, 0, 2], [9, 4, 2, 0]];
    let n = cost.len();
    let size = 1 << n;
    let mut dp = vec![vec![-1; n]; size];
    let mut prev = vec![vec![-1; n]; size];
    dp[1][0] = 0;
    for mask in 1..size {
        for u in 0..n {
            if dp[mask][u] < 0 {
                continue;
            }
            for v in 0..n {
                let bit = 1 << v;
                if mask & bit == 0 {
                    let next = mask + bit;
                    let d = dp[mask][u] + cost[u][v];
                    if dp[next][v] < 0 || d < dp[next][v] {
                        dp[next][v] = d;
                        prev[next][v] = u;
                    }
                }
            }
        }
    }
    let mut state = size - 1;
    let mut last = 0;
    for i in 1..n {
        if dp[state][last] < 0 || dp[state][i] < dp[state][last] {
            last = i;
        }
    }
    let ans = dp[state][last];
    let mut path = vec![];
    while last >= 0 {
        path.push(last);
        let v = prev[state][last];
        state -= 1 << last;
        last = v;
    }
    println!("最小 {} / 逆順 {:?}", ans, path);
}
