fn main() {
    let mods=[6,8,9];
    let rem=[4,2,1];
    let mut values=vec![];
    let mut periods=vec![];
    let mut x=0;
    let mut period=1;
    let mut ok=true;
    for i in 0..mods.len() {
        let mut a=period;
        let mut b=mods[i];
        while b>0 { let t=a%b; a=b; b=t; }
        if (rem[i]-x)%a!=0 { ok=false; break; }
        while x%mods[i]!=rem[i] { x+=period; }
        period=period/a*mods[i];
        values.push(x);
        periods.push(period);
    }
    if ok { println!("解 {} / 周期 {}",x,period); }
    else { println!("解なし"); }
}
