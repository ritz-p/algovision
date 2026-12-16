fn main() {
    let height=[10,30,40,20,25,12];
    let limit=2;
    let n=height.len();
    let mut dp=vec![999999;n];
    let mut prev=vec![-1;n];
    dp[0]=0;
    for i in 1..n {
        let mut lo=i-limit;
        if lo<0 { lo=0; }
        for j in lo..i {
            let mut delta=height[i]-height[j];
            if delta<0 { delta=-delta; }
            let cost=dp[j]+delta;
            if cost<dp[i] { dp[i]=cost; prev[i]=j; }
        }
    }
    let mut path=vec![];
    let mut cur=n-1;
    while cur>=0 { path.push(cur); cur=prev[cur]; }
    println!("最小費用 {} 逆順 {:?}",dp[n-1],path);
}
