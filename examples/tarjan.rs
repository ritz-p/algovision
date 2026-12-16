fn main() {
    let edges=[[0,1,0,0,0,0],[0,0,1,0,0,0],[1,0,0,1,0,0],[0,0,0,0,1,0],[0,0,0,1,0,1],[0,0,0,0,0,0]];
    let n=edges.len();
    let mut disc=vec![0;n];
    let mut low=vec![0;n];
    let mut comp=vec![0;n];
    let mut cursor=vec![0;n];
    let mut path=vec![];
    let mut active=vec![];
    let mut time=0;
    let mut count=0;
    for root in 0..n {
        if disc[root]>0 { continue; }
        path.push(root);
        while path.len()>0 {
            let u=path[path.len()-1];
            if disc[u]==0 {
                time+=1;
                disc[u]=time;
                low[u]=time;
                active.push(u);
            }
            if cursor[u]<n {
                let v=cursor[u];
                cursor[u]+=1;
                if edges[u][v]==0 { continue; }
                if disc[v]==0 { path.push(v); }
                else if comp[v]==0 && disc[v]<low[u] { low[u]=disc[v]; }
                continue;
            }
            path.pop();
            if low[u]==disc[u] {
                count+=1;
                loop {
                    let v=active.remove(active.len()-1);
                    comp[v]=count;
                    if v==u { break; }
                }
            }
            if path.len()>0 {
                let p=path[path.len()-1];
                if low[u]<low[p] { low[p]=low[u]; }
            }
        }
    }
    println!("成分 {} / {:?}",count,comp);
}
