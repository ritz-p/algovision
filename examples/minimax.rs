fn main() {
    let leaves=[3,5,6,9,1,2,0,7];
    let n=leaves.len();
    let mut score=vec![0;2*n];
    let mut choice=vec![0;2*n];
    for i in 0..n { score[n+i]=leaves[i]; }
    for j in 1..n {
        let u=n-j;
        let mut depth=0;
        let mut p=u;
        while p>1 { p=p/2; depth+=1; }
        let a=u*2;
        let b=a+1;
        choice[u]=a;
        if (depth%2==0 && score[a]<score[b]) || (depth%2==1 && score[a]>score[b]) { choice[u]=b; }
        score[u]=score[choice[u]];
    }
    let mut path=vec![1];
    let mut u=1;
    while u<n { u=choice[u]; path.push(u); }
    println!("評価 {} / 経路 {:?}",score[1],path);
}
