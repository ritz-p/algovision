fn main() {
    let pref = [[0, 1, 2], [0, 2, 1], [1, 0, 2]];
    let rank = [[1, 0, 2], [0, 2, 1], [2, 1, 0]];
    let n = pref.len();
    let mut mate = vec![-1; n];
    let mut next = vec![0; n];
    let mut free = vec![];
    for i in 0..n {
        free.push(i);
    }
    while free.len() > 0 {
        let u = free.remove(0);
        let v = pref[u][next[u]];
        next[u] += 1;
        let old = mate[v];
        if old < 0 || rank[v][u] < rank[v][old] {
            mate[v] = u;
            if old >= 0 {
                free.push(old);
            }
        } else {
            free.push(u);
        }
    }
    println!("相手 {:?}", mate);
}
