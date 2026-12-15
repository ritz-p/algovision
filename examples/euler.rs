fn main() {
    // 無向単純グラフ。奇数次数の頂点があればそこから出発
    let edge = [[0,1,1,0,0],[1,0,1,0,0],[1,1,0,1,1],[0,0,1,0,1],[0,0,1,1,0]];
    let n = edge.len();
    let mut rest = edge;
    let mut start = 0;
    let mut odd = 0;
    let mut degree = 0;
    for i in 0..n {
        let mut d = 0;
        for j in 0..n { d += edge[i][j]; }
        if d > 0 && odd == 0 { start = i; }
        if d % 2 == 1 { odd += 1; }
        degree += d;
    }
    let mut stack = vec![start];
    let mut path = vec![];
    while stack.len() > 0 && odd <= 2 {
        let u = stack[stack.len()-1];
        let mut v = 0;
        while v < n && rest[u][v] == 0 { v += 1; }
        if v == n {
            path.push(u);
            stack.pop();
        } else {
            rest[u][v] = 0;
            rest[v][u] = 0;
            stack.push(v);
        }
    }
    if path.len() == degree / 2 + 1 {
        println!("オイラー路 {:?}", path);
    } else { println!("オイラー路なし"); }
}
