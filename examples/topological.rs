fn main() {
    let edges = [
        [0,1,1,0,0,0,0],
        [0,0,0,1,1,0,0],
        [0,0,0,0,1,1,0],
        [0,0,0,0,0,0,1],
        [0,0,0,0,0,0,1],
        [0,0,0,0,0,0,1],
        [0,0,0,0,0,0,0],
    ];
    let n = edges.len();
    let mut degree = vec![0; n];
    for i in 0..n {
        for j in 0..n {
            if edges[i][j] != 0 { degree[j] += 1; }
        }
    }
    let mut queue = vec![];
    let mut order = vec![];
    for i in 0..n {
        if degree[i] == 0 { queue.push(i); }
    }
    // 入次数が 0 になった頂点から取り出す
    while queue.len() > 0 {
        let u = queue.remove(0);
        order.push(u);
        for v in 0..n {
            if edges[u][v] != 0 {
                degree[v] = degree[v] - 1;
                if degree[v] == 0 { queue.push(v); }
            }
        }
    }
    if order.len() == n {
        println!("順序 = {:?}", order);
    } else {
        println!("閉路を検出");
    }
}
