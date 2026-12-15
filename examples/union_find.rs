fn main() {
    let n = 8;
    let mut parent = vec![];
    let mut size = vec![1; n];
    for i in 0..n { parent.push(i); }

    // 同じ集合への問い合わせでも経路を圧縮する
    let pairs = [[0,1],[2,3],[0,2],[4,5],[6,7],[4,6],[0,4],[7,3]];
    for i in 0..pairs.len() {
        let mut roots = vec![];
        for j in 0..2 {
            let mut x = pairs[i][j];
            let mut path = vec![];
            while x != parent[x] {
                path.push(x);
                x = parent[x];
            }
            for k in 0..path.len() {
                let child = path[k];
                parent[child] = x;
            }
            roots.push(x);
        }
        if size[roots[0]] < size[roots[1]] { roots.swap(0, 1); }
        let a = roots[0];
        let b = roots[1];
        if a != b {
            parent[b] = a;
            size[a] = size[a] + size[b];
        }
    }
    println!("親 = {:?}", parent);
}
