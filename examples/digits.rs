fn main() {
    // 0 以上、指定した上限以下で 4 と 9 を含まない数を数える
    let digits = [4,2,7];
    let n = digits.len();
    let mut dp = vec![vec![0;2];n+1];
    let mut best = vec![vec![-1;2];n+1];
    dp[0][0] = 1;
    best[0][0] = 0;
    for i in 0..n {
        for small in 0..2 {
            if dp[i][small] > 0 {
                let mut cap = digits[i];
                if small == 1 { cap = 9; }
                for d in 0..=cap {
                    if d != 4 && d != 9 {
                        let mut next = small;
                        if d < digits[i] { next = 1; }
                        dp[i+1][next] += dp[i][small];
                        let x = best[i][small]*10+d;
                        if x > best[i+1][next] { best[i+1][next] = x; }
                    }
                }
            }
        }
    }
    let mut x = best[n][0];
    if x < best[n][1] { x = best[n][1]; }
    let mut path = vec![0;n];
    for j in 1..=n {
        path[n-j] = x%10;
        x /= 10;
    }
    println!("個数 {}　最大の例 {:?}",dp[n][0]+dp[n][1],path);
}
