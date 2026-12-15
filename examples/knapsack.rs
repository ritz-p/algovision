// @viz grid dp
fn main() {
    let weight = [2, 3, 4, 5];
    let value = [3, 4, 5, 8];
    let cap = 8;
    let mut dp = vec![vec![0; cap + 1]; weight.len() + 1];

    for i in 1..=weight.len() {
        let w = weight[i - 1];
        for c in 0..=cap {
            let mut best = dp[i - 1][c];
            if c >= w {
                let take = dp[i - 1][c - w] + value[i - 1];
                if take > best {
                    best = take;
                }
            }
            dp[i][c] = best;
        }
    }
    println!("最大価値 = {}", dp[weight.len()][cap]);
}
