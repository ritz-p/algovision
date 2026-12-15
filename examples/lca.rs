fn main() {
    // 親の番号は子より小さい。根の親は根自身
    let parent = [0,0,0,1,1,2,2,3,3,6];
    let n = parent.len();
    let mut depth = vec![0;n];
    let mut levels = 1;
    while (1 << levels) < n { levels += 1; }
    let mut up = vec![vec![0;n];levels];
    for v in 1..n {
        depth[v] = depth[parent[v]]+1;
        up[0][v] = parent[v];
    }
    for k in 1..levels {
        for v in 0..n { up[k][v] = up[k-1][up[k-1][v]]; }
    }
    let mut a = 8;
    let mut b = 5;
    if depth[a]<depth[b] {
        let temp = a;
        a = b;
        b = temp;
    }
    let gap = depth[a]-depth[b];
    for k in 0..levels {
        if (gap & (1 << k)) != 0 { a = up[k][a]; }
    }
    let mut k = levels;
    while k>0 {
        k -= 1;
        if up[k][a]!=up[k][b] {
            a = up[k][a];
            b = up[k][b];
        }
    }
    let mut answer = a;
    if a!=b { answer = parent[a]; }
    println!("最近共通祖先 = {}",answer);
}
