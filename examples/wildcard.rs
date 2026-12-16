fn main() {
    let text = [1, 2, 3, 4, 5];
    let pat = [1, -2, -1, 5];
    let n = text.len();
    let m = pat.len();
    let mut dp = vec![vec![0; n + 1]; m + 1];
    dp[0][0] = 1;
    for i in 1..=m {
        let c = pat[i - 1];
        for j in 0..=n {
            if c == -2 {
                if dp[i - 1][j] > 0 || (j > 0 && dp[i][j - 1] > 0) {
                    dp[i][j] = 1;
                }
            } else if j > 0 && (c == -1 || c == text[j - 1]) {
                dp[i][j] = dp[i - 1][j - 1];
            }
        }
    }
    println!("一致 {}", dp[m][n]);
}
