fn main() {
    // 記号を整数で表した 2 つの列
    let a = [1, 2, 3, 2, 4, 1, 2];
    let b = [2, 4, 3, 1, 2, 1];
    let width = b.len() + 1;
    let mut dp = vec![vec![0; width]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let mut best = dp[i-1][j];
            if dp[i][j-1] > best { best = dp[i][j-1]; }
            if a[i-1] == b[j-1] { best = dp[i-1][j-1] + 1; }
            dp[i][j] = best;
        }
    }
    let mut row = a.len();
    let mut col = b.len();
    let mut trail = vec![];
    let mut found = vec![];
    while row > 0 && col > 0 {
        trail.push(row * width + col);
        let here = dp[row][col];
        if a[row-1] == b[col-1] {
            found.push(a[row-1]);
            row -= 1;
            col -= 1;
        } else if dp[row-1][col] == here {
            row -= 1;
        } else {
            col -= 1;
        }
    }
    trail.push(row * width + col);
    for k in 0..found.len()/2 { found.swap(k, found.len()-1-k); }
    println!("最長共通部分列 = {:?}", found);
}
