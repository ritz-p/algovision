fn main() {
    let p=17;
    let mut orders=vec![];
    let mut roots=vec![];
    for g in 1..p {
        let mut y=1;
        let mut order=0;
        loop {
            y=(y*g)%p;
            order+=1;
            if y==1 { break; }
        }
        orders.push(order);
        if order==p-1 { roots.push(g); }
    }
    println!("原始根 {:?}",roots);
}
