fn main() {
    let digits=[2,5,0];
    let target=7;
    let n=digits.len();
    // 行 2*i は上限と同じ、2*i+1 は上限より小さい
    let mut dp=vec![vec![0;target+1];2*(n+1)];
    dp[0][0]=1;
    for i in 0..n {
        for less in 0..2 {
            let mut limit=9;
            if less==0 { limit=digits[i]; }
            for sum in 0..target+1 {
                let ways=dp[2*i+less][sum];
                if ways==0 { continue; }
                for d in 0..limit+1 {
                    if sum+d>target { break; }
                    let mut flag=less;
                    if d<limit { flag=1; }
                    dp[2*(i+1)+flag][sum+d]+=ways;
                }
            }
        }
    }
    let answer=dp[2*n][target]+dp[2*n+1][target];
    println!("個数 {}",answer);
}
