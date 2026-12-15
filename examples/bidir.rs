fn main() {
    let edge = [[0,1,1,0,0,0],[1,0,0,1,0,0],[1,0,0,0,1,0],[0,1,0,0,1,1],[0,0,1,1,0,1],[0,0,0,1,1,0]];
    let start=0;
    let goal=5;
    let n=edge.len();
    let mut front=vec![-1;n];
    let mut back=vec![-1;n];
    front[start]=0;
    back[goal]=0;
    let mut meet=-1;
    let mut best=999;
    if start==goal { best=0; meet=start; }
    for depth in 0..n {
        if meet>=0 { break; }
        for u in 0..n {
            for v in 0..n {
                if edge[u][v]==0 { continue; }
                if front[u]==depth && front[v]<0 { front[v]=depth+1; }
                if back[v]==depth && back[u]<0 { back[u]=depth+1; }
            }
        }
        // 同じ深さの層を調べ終えてから合流点を決める
        for i in 0..n {
            if front[i]>=0 && back[i]>=0 && front[i]+back[i]<best {
                best=front[i]+back[i];
                meet=i;
            }
        }
    }
    if meet<0 { best=-1; }
    println!("距離 {} 合流 {}",best,meet);
}
