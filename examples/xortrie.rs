fn main() {
    let data=[1,3,4,6];
    let target=2;
    let bits=3;
    let mut child=vec![vec![-1;2];1+bits*data.len()];
    let mut used=1;
    for x in data {
        let mut p=0;
        let mut b=bits;
        while b>0 {
            b-=1;
            let bit=(x>>b)&1;
            if child[p][bit]<0 { child[p][bit]=used; used+=1; }
            p=child[p][bit];
        }
    }
    let mut path=vec![0];
    let mut pos=0;
    let mut b=bits;
    let mut answer=0;
    while b>0 {
        b-=1;
        let mut bit=1-((target>>b)&1);
        if child[pos][bit]<0 { bit=1-bit; }
        else { answer+=1<<b; }
        pos=child[pos][bit];
        path.push(pos);
    }
    println!("最大 XOR {} / 相手 {}",answer,answer^target);
}
