fn main() {
    let a=[0,1,2,3];
    let b=[0,2,1,3,0];
    let m=a.len();
    let n=b.len();
    let mut dp=vec![vec![0;n+1];m+1];
    for i in 0..m+1 { dp[i][0]=i; }
    for j in 0..n+1 { dp[0][j]=j; }
    for i in 1..m+1 {
        for j in 1..n+1 {
            let mut cost=dp[i-1][j-1];
            if a[i-1]!=b[j-1] { cost+=1; }
            if dp[i-1][j]+1<cost { cost=dp[i-1][j]+1; }
            if dp[i][j-1]+1<cost { cost=dp[i][j-1]+1; }
            dp[i][j]=cost;
        }
    }
    // 末尾から復元。0 一致、1 置換、2 削除、3 挿入
    let mut path=Vec::new();
    let mut i=m;
    let mut j=n;
    while i>0 || j>0 {
        if i>0 && dp[i][j]==dp[i-1][j]+1 { path.push(2); i-=1; }
        else if j>0 && dp[i][j]==dp[i][j-1]+1 { path.push(3); j-=1; }
        else {
            if a[i-1]==b[j-1] { path.push(0); } else { path.push(1); }
            i-=1;
            j-=1;
        }
    }
    println!("距離 {} 逆順 {:?}",dp[m][n],path);
}
