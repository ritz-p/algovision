fn main() {
    // 各試行は 4 通りのうち win[i] 通りが成功
    let win=[1,3,2,3,1];
    let threshold=3;
    let n=win.len();
    let mut ways=vec![vec![0;n+1];n+1];
    let mut den=vec![1];
    ways[0][0]=1;
    for i in 0..n {
        den.push(den[i]*4);
        for j in 0..=i {
            ways[i+1][j]+=ways[i][j]*(4-win[i]);
            ways[i+1][j+1]+=ways[i][j]*win[i];
        }
    }
    let mut favorable=0;
    for j in threshold..=n { favorable+=ways[n][j]; }
    println!("成功確率 {}/{}",favorable,den[n]);
}
