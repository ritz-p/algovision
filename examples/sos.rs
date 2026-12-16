fn main() {
    let a=[2,1,4,0,3,1,2,5];
    let mut sums=a;
    let mut bit=1;
    while bit<a.len() {
        for mask in 0..a.len() {
            if (mask & bit)!=0 { sums[mask]+=sums[mask^bit]; }
        }
        bit*=2;
    }
    println!("部分集合和 {:?}",sums);
}
