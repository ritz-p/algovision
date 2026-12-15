fn main() {
    let p=23;
    let g=5;
    let target=17;
    let mut m=1;
    while m*m<p-1 { m+=1; }
    let mut baby=vec![];
    let mut lookup=vec![-1;p];
    let mut x=1;
    for j in 0..m {
        baby.push(x);
        if lookup[x]<0 { lookup[x]=j; }
        x=(x*g)%p;
    }
    let mut inv=1;
    while (inv*x)%p!=1 { inv+=1; }
    let mut giant=vec![];
    let mut y=target;
    let mut answer=-1;
    for i in 0..m {
        giant.push(y);
        if lookup[y]>=0 { answer=i*m+lookup[y]; break; }
        y=(y*inv)%p;
    }
    println!("指数 {}",answer);
}
