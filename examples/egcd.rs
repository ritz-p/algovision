fn main() {
    let a=240;
    let b=46;
    let mut rem=vec![a,b];
    let mut x=vec![1,0];
    let mut y=vec![0,1];
    let mut i=1;
    while rem[i]!=0 {
        let q=rem[i-1]/rem[i];
        rem.push(rem[i-1]-q*rem[i]);
        x.push(x[i-1]-q*x[i]);
        y.push(y[i-1]-q*y[i]);
        i+=1;
    }
    println!("最大公約数 {} 係数 {} {}",rem[i-1],x[i-1],y[i-1]);
}
