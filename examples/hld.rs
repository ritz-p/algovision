fn main() {
    // 根の親は -1、親番号は子番号より小さくする
    let parent = [-1,0,0,1,1,2,4,4,6];
    let n = parent.len();
    let mut size = vec![1;n];
    let mut heavy = vec![-1;n];
    let mut head = vec![0;n];
    for j in 1..n {
        let u = n-j;
        let p = parent[u];
        size[p] += size[u];
        if heavy[p] < 0 || size[u] > size[heavy[p]] { heavy[p] = u; }
    }
    for u in 1..n {
        let p = parent[u];
        if heavy[p] == u { head[u] = head[p]; }
        else { head[u] = u; }
    }
    println!("各パスの先頭 {:?}", head);
}
