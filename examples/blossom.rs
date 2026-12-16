fn main() {
    // 0,1,2 の奇閉路。無向・自己辺なし
    let edges=[[0,1,1,1,0,0],[1,0,1,0,0,0],[1,1,0,0,0,0],[1,0,0,0,1,0],[0,0,0,1,0,1],[0,0,0,0,1,0]];
    let n=edges.len();
    let mut mate=vec![-1;n];
    let mut size=0;
    let mut contractions=0;
    for root in 0..n {
        if mate[root]>=0 { continue; }
        let mut base=vec![];
        for i in 0..n { base.push(i); }
        let mut pred=vec![-1;n];
        let mut seen=vec![0;n];
        let mut queue=vec![root];
        seen[root]=1;
        let mut end=-1;
        while queue.len()>0 && end<0 {
            let u=queue.remove(0);
            for v in 0..n {
                if edges[u][v]==0 || base[u]==base[v] || mate[u]==v { continue; }
                if v==root || (mate[v]>=0 && pred[mate[v]]>=0) {
                    // 偶数距離の二頂点の共通祖先を求める
                    let mut mark=vec![0;n];
                    let mut a=base[u];
                    loop {
                        mark[a]=1;
                        if mate[a]<0 { break; }
                        a=base[pred[mate[a]]];
                    }
                    let mut b=base[v];
                    while mark[b]==0 { b=base[pred[mate[b]]]; }
                    let mut flower=vec![0;n];
                    for side in 0..2 {
                        let mut x=u;
                        let mut y=v;
                        if side==1 { x=v; y=u; }
                        while base[x]!=b {
                            flower[base[x]]=1;
                            flower[base[mate[x]]]=1;
                            pred[x]=y;
                            y=mate[x];
                            x=pred[y];
                        }
                    }
                    for i in 0..n {
                        if flower[base[i]]!=0 {
                            base[i]=b;
                            if seen[i]==0 { seen[i]=1; queue.push(i); }
                        }
                    }
                    contractions+=1;
                } else if pred[v]<0 {
                    pred[v]=u;
                    if mate[v]<0 { end=v; break; }
                    let next=mate[v];
                    seen[next]=1;
                    queue.push(next);
                }
            }
        }
        if end>=0 { size+=1; }
        while end>=0 {
            let p=pred[end];
            let next=mate[p];
            mate[end]=p;
            mate[p]=end;
            end=next;
        }
    }
    println!("最大マッチング {} / 縮約 {} / {:?}",size,contractions,mate);
}
