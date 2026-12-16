fn main() {
    // 始点 0 から全頂点に到達可能な有向グラフ
    let edges=[[0,1,1,0,0,0],[0,0,0,1,0,0],[0,0,0,1,0,0],[0,0,0,0,1,1],[0,0,0,1,0,0],[0,0,0,0,0,0]];
    let n=edges.len();
    let mut dom=vec![(1<<n)-1;n];
    dom[0]=1;
    let mut changed=true;
    while changed {
        changed=false;
        for v in 1..n {
            let mut mask=(1<<n)-1;
            for u in 0..n { if edges[u][v]>0 { mask=mask&dom[u]; } }
            mask=mask|(1<<v);
            if dom[v]!=mask { dom[v]=mask; changed=true; }
        }
    }
    let mut parent=vec![-1;n];
    for v in 1..n {
        for u in 0..n {
            if u==v || (dom[v]&(1<<u))==0 { continue; }
            if parent[v]<0 || (dom[u]&(1<<parent[v]))!=0 { parent[v]=u; }
        }
    }
    println!("直接支配点 {:?}",parent);
}
