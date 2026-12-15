fn main() {
    let cap=[[0,5,4,0,0],[0,0,2,3,1],[0,0,0,2,3],[0,0,0,0,6],[0,0,0,0,0]];
    let n=cap.len();
    let goal=n-1;
    let mut res=vec![vec![0;n];n];
    for i in 0..n { for j in 0..n { res[i][j]=cap[i][j]; } }
    let mut flow=0;
    loop {
        let mut prev=vec![-1;n];
        let mut queue=vec![0];
        prev[0]=0;
        while queue.len()>0 {
            let u=queue.remove(0);
            for v in 0..n {
                if prev[v]<0 && res[u][v]>0 { prev[v]=u; queue.push(v); }
            }
        }
        if prev[goal]<0 { break; }
        let mut delta=999;
        let mut v=goal;
        while v!=0 {
            let u=prev[v];
            if res[u][v]<delta { delta=res[u][v]; }
            v=u;
        }
        v=goal;
        while v!=0 {
            let u=prev[v];
            res[u][v]-=delta;
            res[v][u]+=delta;
            v=u;
        }
        flow+=delta;
    }
    println!("最大流 {}",flow);
}
