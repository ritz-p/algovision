fn main() {
    // dp[i] = min(dp[j] + (x[i]-x[j])² + fee)
    let x=[0,2,3,7,9,15,16];
    let fee=6;
    let n=x.len();
    let mut dp=vec![0;n];
    let mut hull=vec![0];
    let mut parent=vec![-1;n];
    for i in 1..n {
        while hull.len()>1 {
            let a=hull[0];
            let b=hull[1];
            if dp[a]+(x[i]-x[a])*(x[i]-x[a])<dp[b]+(x[i]-x[b])*(x[i]-x[b]) { break; }
            hull.remove(0);
        }
        let j=hull[0];
        dp[i]=dp[j]+(x[i]-x[j])*(x[i]-x[j])+fee;
        parent[i]=j;
        while hull.len()>1 {
            let a=hull[hull.len()-2];
            let b=hull[hull.len()-1];
            let u=dp[a]+x[a]*x[a];
            let v=dp[b]+x[b]*x[b];
            let w=dp[i]+x[i]*x[i];
            if (v-u)*(x[i]-x[b])<(w-v)*(x[b]-x[a]) { break; }
            hull.pop();
        }
        hull.push(i);
    }
    println!("費用 {:?}",dp);
}
