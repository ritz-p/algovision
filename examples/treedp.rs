fn main() {
    let parent = [-1,0,0,1,1,2,2,5];
    let n = parent.len();
    let mut take = vec![1;n];
    let mut skip = vec![0;n];
    for j in 1..n {
        let u = n-j;
        let p = parent[u];
        take[p] += skip[u];
        if take[u] > skip[u] { skip[p] += take[u]; }
        else { skip[p] += skip[u]; }
    }
    let mut chosen = vec![0;n];
    let mut path = vec![];
    for u in 0..n {
        if (u == 0 || chosen[parent[u]] == 0) && take[u] > skip[u] {
            chosen[u] = 1;
            path.push(u);
        }
    }
    println!("独立集合 {:?}　大きさ {}",path,path.len());
}
