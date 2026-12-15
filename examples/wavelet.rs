fn main() {
    let mut data=vec![5,1,6,2,7,3,1,0];
    let n=data.len();
    let mut lo=1;
    let mut hi=7;
    let mut rank=2;
    let mut bits=vec![vec![0;n];3];
    let mut zeros=vec![0;3];
    let mut pref=vec![vec![0;n+1];3];
    for d in 0..3 {
        let mut a=Vec::new();
        let mut b=Vec::new();
        for i in 0..n {
            let bit=(data[i]>>(2-d)) & 1;
            bits[d][i]=bit;
            pref[d][i+1]=pref[d][i]+bit;
            if bit==0 { a.push(data[i]); }
            else { b.push(data[i]); }
        }
        zeros[d]=a.len();
        for x in b { a.push(x); }
        data=a;
    }
    let mut answer=0;
    for d in 0..3 {
        let l=pref[d][lo];
        let r=pref[d][hi];
        let count=hi-lo-(r-l);
        answer*=2;
        if rank<count { lo-=l; hi-=r; }
        else {
            answer+=1;
            rank-=count;
            lo=zeros[d]+l;
            hi=zeros[d]+r;
        }
    }
    println!("指定順位 {}",answer);
}
