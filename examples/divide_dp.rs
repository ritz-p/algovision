fn main() {
    // 非負の列を groups 個に分割し、区間和の二乗の合計を最小化
    let data=[2,1,4,3,2,5];
    let groups=3;
    let n=data.len();
    let mut sum=vec![0;n+1];
    for i in 0..n { sum[i+1]=sum[i]+data[i]; }
    let mut dp=vec![vec![999999;n+1];groups+1];
    let mut opt=vec![vec![-1;n+1];groups+1];
    dp[0][0]=0;
    for g in 1..groups+1 {
        let mut jobs=vec![g,n,g-1,n-1];
        while jobs.len()>0 {
            let hi=jobs.remove(jobs.len()-1);
            let lo=jobs.remove(jobs.len()-1);
            let r=jobs.remove(jobs.len()-1);
            let l=jobs.remove(jobs.len()-1);
            let mid=(l+r)/2;
            for k in lo..hi+1 {
                if k>=mid { break; }
                let w=sum[mid]-sum[k];
                let cost=dp[g-1][k]+w*w;
                if cost<dp[g][mid] { dp[g][mid]=cost;opt[g][mid]=k; }
            }
            if l<mid { jobs.push(l);jobs.push(mid-1);jobs.push(lo);jobs.push(opt[g][mid]); }
            if mid<r { jobs.push(mid+1);jobs.push(r);jobs.push(opt[g][mid]);jobs.push(hi); }
        }
    }
    println!("最小費用 {}",dp[groups][n]);
}
