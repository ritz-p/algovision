fn main() {
    let n=8051;
    let mut slow=vec![2];
    let mut fast=vec![2];
    let mut gcd=vec![1];
    let mut x=2;
    let mut y=2;
    let mut factor=1;
    for i in 0..48 {
        x=(x*x+1)%n;
        y=(y*y+1)%n;
        y=(y*y+1)%n;
        slow.push(x);
        fast.push(y);
        let mut a=x-y;
        if a<0 { a=-a; }
        let mut b=n;
        while b!=0 { let r=a%b; a=b; b=r; }
        factor=a;
        gcd.push(a);
        if a!=1 { break; }
    }
    if factor>1 && factor<n { println!("因子 {}",factor); }
    else { println!("因子未検出"); }
}
