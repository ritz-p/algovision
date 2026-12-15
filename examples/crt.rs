fn main() {
    let mods=[3,5,7];
    let rem=[2,3,2];
    let mut x=0;
    let mut period=1;
    let mut answers=Vec::new();
    for i in 0..mods.len() {
        let m=mods[i];
        // 拡張ユークリッド法で period の逆元を計算
        let mut a=period;
        let mut b=m;
        let mut s=1;
        let mut t=0;
        while b!=0 {
            let q=a/b;
            let r=a-q*b;
            let u=s-q*t;
            a=b;
            b=r;
            s=t;
            t=u;
        }
        if a!=1 { println!("互いに素でない法"); return; }
        let k=(((rem[i]-x)*s)%m+m)%m;
        x+=period*k;
        period*=m;
        answers.push(x);
    }
    println!("x = {} (mod {})",x,period);
}
