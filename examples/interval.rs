fn main() {
    let dim = [10,30,5,60,4];
    let n = dim.len()-1;
    let mut dp = vec![vec![0;n];n];
    let mut split = vec![vec![-1;n];n];
    for width in 1..n {
        for i in 0..n-width {
            let j = i+width;
            for k in i..j {
                let cost = dp[i][k]+dp[k+1][j]+dim[i]*dim[k+1]*dim[j+1];
                if split[i][j] < 0 || cost < dp[i][j] {
                    dp[i][j] = cost;
                    split[i][j] = k;
                }
            }
        }
    }
    // 左右の区間をたどり、分割位置を復元
    let mut stack = vec![n-1];
    let mut path = vec![];
    while stack.len() > 0 {
        let cell = stack.remove(stack.len()-1);
        let i = cell/n;
        let j = cell%n;
        let k = split[i][j];
        if k >= 0 {
            path.push(k);
            stack.push((k+1)*n+j);
            stack.push(i*n+k);
        }
    }
    println!("最小乗算回数 {}　分割位置（先行順） {:?}",dp[0][n-1],path);
}
