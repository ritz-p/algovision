fn main() {
    let a=[4,1,3,5,2];
    let n=a.len();
    let mut sum=vec![0;n+1];
    let mut dp=vec![vec![0;n];n];
    let mut opt=vec![vec![0;n];n];
    for i in 0..n { opt[i][i]=i; sum[i+1]=sum[i]+a[i]; }
    for width in 2..n+1 {
        for i in 0..n-width+1 {
            let j=i+width-1;
            let lo=opt[i][j-1];
            let mut hi=opt[i+1][j];
            if hi>=j { hi=j-1; }
            dp[i][j]=999999;
            for k in lo..hi+1 {
                let cost=dp[i][k]+dp[k+1][j]+sum[j+1]-sum[i];
                if cost<dp[i][j] { dp[i][j]=cost; opt[i][j]=k; }
            }
        }
    }
    println!("最小費用 {}",dp[0][n-1]);
}
