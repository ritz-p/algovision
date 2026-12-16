fn main() {
    let text=[2,1,3,1,3,1];
    let n=text.len();
    let mut i=0;
    let mut j=1;
    let mut k=0;
    while i<n && j<n && k<n {
        let a=text[(i+k)%n];
        let b=text[(j+k)%n];
        if a==b { k+=1; continue; }
        if a>b { i+=k+1; if i==j { i+=1; } }
        else { j+=k+1; if i==j { j+=1; } }
        k=0;
    }
    let mut best=i;
    if j<best { best=j; }
    let mut result=vec![];
    for t in 0..n { result.push(text[(best+t)%n]); }
    println!("開始 {} / {:?}",best,result);
}
