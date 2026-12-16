fn main() {
    let turns = 4;
    let goal = 6;
    let mut dp = vec![vec![0; goal + 1]; turns + 1];
    let mut action = vec![vec![0; goal + 1]; turns + 1];
    let mut den = 1;
    dp[0][0] = 1;
    for t in 1..=turns {
        den *= 2;
        dp[t][0] = den;
        for i in 1..=goal {
            let mut j = i - 3;
            if j < 0 {
                j = 0;
            }
            let safe = dp[t - 1][i - 1] * 2;
            let risk = dp[t - 1][j] + dp[t - 1][i];
            dp[t][i] = safe;
            if risk > safe {
                dp[t][i] = risk;
                action[t][i] = 1;
            }
        }
    }
    println!("勝率 {}/{}", dp[turns][goal], den);
}
