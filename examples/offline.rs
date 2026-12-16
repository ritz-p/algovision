fn main() {
    // 各辺は [開始, 終了) で有効。時刻ごとに 0 と n-1 を照会
    let edges = [[0, 1, 0, 4], [1, 2, 1, 3], [2, 3, 0, 4], [0, 3, 3, 4]];
    let n = 4;
    let times = 4;
    let mut parent = vec![-1; n];
    let mut ans = vec![0; times];
    let mut starts = vec![0];
    let mut ends = vec![times];
    let mut undo = vec![];
    while starts.len() > 0 {
        let l = starts.remove(starts.len() - 1);
        let r = ends.remove(ends.len() - 1);
        if l < 0 {
            while undo.len() > r {
                let v = undo.remove(undo.len() - 1);
                parent[v] = -1;
            }
            continue;
        }
        starts.push(-1);
        ends.push(undo.len());
        for i in 0..edges.len() {
            if edges[i][2] <= l && r <= edges[i][3] {
                let mut a = edges[i][0];
                let mut b = edges[i][1];
                while parent[a] >= 0 {
                    a = parent[a];
                }
                while parent[b] >= 0 {
                    b = parent[b];
                }
                if a != b {
                    parent[a] = b;
                    undo.push(a);
                }
            }
        }
        if r - l == 1 {
            let mut x = 0;
            let mut y = n - 1;
            while parent[x] >= 0 {
                x = parent[x];
            }
            while parent[y] >= 0 {
                y = parent[y];
            }
            if x == y {
                ans[l] = 1;
            }
        } else {
            let m = (l + r) / 2;
            starts.push(m);
            ends.push(r);
            starts.push(l);
            ends.push(m);
        }
    }
    println!("連結 {:?}", ans);
}
