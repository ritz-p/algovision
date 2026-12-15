fn main() {
    // 始点、終点、重み。仮想始点から全頂点に重み 0 の辺を張る
    let edges = [[0,1,3],[0,2,6],[1,2,-2],[2,3,2],[3,0,1],[3,1,4]];
    let n = 4;
    let mut h = vec![0;n];
    let mut negative = false;
    for pass in 0..n {
        for e in 0..edges.len() {
            let u = edges[e][0];
            let v = edges[e][1];
            let cost = h[u] + edges[e][2];
            if cost < h[v] {
                h[v] = cost;
                if pass == n-1 { negative = true; }
            }
        }
    }
    if negative { println!("負閉路"); return; }
    let mut dist = vec![vec![999;n];n];
    for start in 0..n {
        let mut done = vec![0;n];
        dist[start][start] = 0;
        for round in 0..n {
            let mut u = -1;
            for i in 0..n {
                if done[i]==0 && (u<0 || dist[start][i]<dist[start][u]) { u=i; }
            }
            if u<0 || dist[start][u]==999 { break; }
            done[u]=1;
            for e in 0..edges.len() {
                if edges[e][0]!=u { continue; }
                let v = edges[e][1];
                let weight = edges[e][2]+h[u]-h[v];
                let next = dist[start][u]+weight;
                if next<dist[start][v] { dist[start][v]=next; }
            }
        }
        // 元の重みに戻す
        for i in 0..n {
            if dist[start][i]!=999 { dist[start][i]+=h[i]-h[start]; }
        }
    }
    println!("{:?}",dist);
}
