fn main() {
    // 担当者ごとに仕事を一つ割り当てる最小費用
    let cost = [[9,2,7,8],[6,4,3,7],[5,8,1,8],[7,6,9,4]];
    let n = cost.len();
    let size = 1 << n;
    let mut dp = vec![99999;size];
    dp[0] = 0;
    for mask in 0..size-1 {
        let mut worker = 0;
        for j in 0..n { worker += (mask >> j) & 1; }
        for job in 0..n {
            if (mask & (1 << job)) == 0 {
                let next = mask | (1 << job);
                let candidate = dp[mask]+cost[worker][job];
                if candidate < dp[next] { dp[next] = candidate; }
            }
        }
    }
    println!("最小費用 = {}",dp[size-1]);
}
