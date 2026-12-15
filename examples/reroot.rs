fn main() {
    let parent=[-1,0,0,1,1,2,5];
    let n=parent.len();
    let mut size=vec![1;n];
    let mut dist=vec![0;n];
    let mut u=n-1;
    while u>0 {
        let p=parent[u];
        size[p]+=size[u];
        dist[p]+=dist[u]+size[u];
        u-=1;
    }
    // 根を親から子へ移す
    for v in 1..n {
        let p=parent[v];
        dist[v]=dist[p]+n-2*size[v];
    }
    println!("距離の和 {:?}",dist);
}
