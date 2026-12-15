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
    // 左上へ戻りながら採用した品物を復元
    let width = cap + 1;
    let mut row = weight.len();
    let mut col = cap;
    let mut trail = vec![];
    let mut found = vec![];
    while row > 0 {
        trail.push(row * width + col);
        if dp[row][col] != dp[row-1][col] {
            found.push(row-1);
            col -= weight[row-1];
        }
        row -= 1;
    }
    trail.push(row * width + col);
    println!("採用品の添字 = {:?}", found);
    println!("最大価値 = {}", dp[weight.len()][cap]);
}
