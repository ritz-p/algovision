fn main() {
    let h = 3;
    let w = 4;
    let n = h * w;
    let states = 1 << w;
    let mut dp = vec![vec![0; states]; n + 1];
    dp[0][0] = 1;
    for i in 0..n {
        for mask in 0..states {
            let ways = dp[i][mask];
            if ways == 0 {
                continue;
            }
            let next = mask >> 1;
            if mask & 1 == 1 {
                dp[i + 1][next] += ways;
            } else {
                if i + w < n {
                    dp[i + 1][next + (states >> 1)] += ways;
                }
                if i % w + 1 < w && mask & 2 == 0 {
                    dp[i + 1][next + 1] += ways;
                }
            }
        }
    }
    println!("敷き方 {}", dp[n][0]);
}
