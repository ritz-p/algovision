fn main() {
    let data=[7,3,8,2,9,5,4,6];
    let lo=1;
    let hi=7;
    let n=data.len();
    let mut log=vec![0;n+1];
    for i in 2..n+1 { log[i]=log[i/2]+1; }
    let mut table=vec![vec![0;n];log[n]+1];
    for i in 0..n { table[0][i]=data[i]; }
    let mut widths=vec![1];
    for k in 1..log[n]+1 {
        let half=widths[k-1];
        widths.push(half*2);
        for i in 0..n-half*2+1 {
            table[k][i]=table[k-1][i];
            if table[k-1][i+half]<table[k][i] { table[k][i]=table[k-1][i+half]; }
        }
    }
    // 半開区間 [lo,hi) を覆う 2 区間
    let row=log[hi-lo];
    let other=hi-widths[row];
    let mut best=table[row][lo];
    if table[row][other]<best { best=table[row][other]; }
    println!("最小値 {}",best);
}
