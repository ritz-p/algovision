fn main() {
    let n=561;
    let bases=[2,3,5,7,11];
    let mut residues=vec![];
    let mut tested=vec![];
    let mut prime=n>=2;
    if n>2 && n%2==0 { prime=false; }
    let mut d=n-1;
    let mut s=0;
    while d>0 && d%2==0 { s+=1; d/=2; }
    for i in 0..bases.len() {
        if !prime || bases[i]>=n { break; }
        let mut a=bases[i];
        let mut exp=d;
        let mut x=1;
        while exp>0 {
            if exp%2==1 { x=x*a%n; }
            a=a*a%n;
            exp/=2;
        }
        residues.push(x);
        tested.push(bases[i]);
        let mut pass=x==1 || x==n-1;
        for r in 1..s {
            if pass { break; }
            x=x*x%n;
            residues.push(x);
            tested.push(bases[i]);
            if x==n-1 { pass=true; }
        }
        if !pass { prime=false; }
    }
    println!("素数 {}",prime);
}
