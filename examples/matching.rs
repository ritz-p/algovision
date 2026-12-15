fn main() {
    // 左右の集合の間にある辺。交互路を BFS で探す
    let edges = [[1,1,0,0],[1,0,0,0],[0,1,1,1],[0,0,1,0]];
    let n = edges.len();
    let m = 4;
    let mut left = vec![-1;n];
    let mut right = vec![-1;m];
    let mut total = 0;
    let mut path = vec![];
    for root in 0..n {
        let mut parent = vec![-1;m];
        let mut q = vec![root];
        let mut end = -1;
        path = vec![];
        while q.len()>0 && end<0 {
            let u = q.remove(0);
            for v in 0..m {
                if edges[u][v]>0 && parent[v]<0 && end<0 {
                    parent[v] = u;
                    if right[v]<0 { end = v; }
                    else { q.push(right[v]); }
                }
            }
        }
        if end>=0 {
            let mut v = end;
            while v>=0 {
                path.push(n+v);
                path.push(parent[v]);
                v = left[parent[v]];
            }
            for i in 0..path.len()/2 {
                let a = path[2*i+1];
                let b = path[2*i]-n;
                left[a] = b;
                right[b] = a;
            }
            total += 1;
        }
    }
    println!("マッチング数 {}　相手 {:?}",total,left);
}
