fn main() {
    // 正の重み、0 は辺なし。0 から n-1 へ
    let edge=[[0,1,3,0,0],[0,0,1,3,0],[0,0,0,1,4],[0,0,0,0,1],[0,0,0,0,0]];
    let n=edge.len();
    let mut best=Vec::new();
    let mut second=Vec::new();
    let mut first=999;
    let mut next=999;
    let mut prefix=0;
    let mut costs=Vec::new();
    // 初回に最短路、以降は分岐点を 1 つずつ変える
    for turn in 0..n {
        if turn>0 && turn>=best.len() { break; }
        let mut start=0;
        let mut blocked=vec![0;n];
        let mut forbidden=-1;
        if turn>0 {
            start=best[turn-1];
            forbidden=best[turn];
            for j in 0..turn-1 { blocked[best[j]]=1; }
        }
        let mut dist=vec![999;n];
        let mut prev=vec![-1;n];
        dist[start]=prefix;
        for pass in 0..n {
            let mut u=-1;
            for i in 0..n {
                if blocked[i]==0 && (u<0 || dist[i]<dist[u]) { u=i; }
            }
            if u<0 || dist[u]>=999 { break; }
            blocked[u]=1;
            for v in 0..n {
                if u==start && v==forbidden { continue; }
                if blocked[v]==0 && edge[u][v]>0 && dist[u]+edge[u][v]<dist[v] {
                    dist[v]=dist[u]+edge[u][v];
                    prev[v]=u;
                }
            }
        }
        costs.push(dist[n-1]);
        if dist[n-1]<next {
            let mut rev=Vec::new();
            let mut p=n-1;
            while p>=0 { rev.push(p); p=prev[p]; }
            let mut route=Vec::new();
            if turn>0 { for j in 0..turn-1 { route.push(best[j]); } }
            while rev.len()>0 { route.push(rev.remove(rev.len()-1)); }
            if turn==0 { best=route; first=dist[n-1]; }
            else { second=route; next=dist[n-1]; }
        }
        if turn>0 { prefix+=edge[start][forbidden]; }
    }
    println!("{} {:?} / {} {:?}",first,best,next,second);
}
