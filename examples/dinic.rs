fn main() {
    // 0 から末尾の頂点へ。各行は有向辺の容量
    let capacity = [
        [0, 7, 5, 0, 0],
        [0, 0, 3, 5, 2],
        [0, 0, 0, 2, 4],
        [0, 0, 0, 0, 6],
        [0, 0, 0, 0, 0],
    ];
    let n = capacity.len();
    let sink = n - 1;
    let mut residual = capacity;
    let mut total = 0;
    let mut path = vec![];
    let mut running = n > 1;
    while running {
        // BFS でレベルグラフを構築
        let mut level = vec![-1; n];
        level[0] = 0;
        let mut q = vec![0];
        let mut head = 0;
        while head < q.len() {
            let u = q[head];
            head += 1;
            for v in 0..n {
                if residual[u][v] > 0 && level[v] < 0 {
                    level[v] = level[u] + 1;
                    q.push(v);
                }
            }
        }
        running = level[sink] >= 0;
        // 同じレベルグラフの中で送れなくなるまで繰り返す
        let mut send = running;
        let mut cursor = vec![0; n];
        while send {
            path = vec![0];
            while path.len() > 0 && path[path.len()-1] != sink {
                let u = path[path.len()-1];
                if cursor[u] == n {
                    // この層ではこれ以上流せない頂点を除外
                    level[u] = -1;
                    path.pop();
                } else {
                    let v = cursor[u];
                    if residual[u][v] > 0 && level[v] == level[u] + 1 {
                        path.push(v);
                    } else {
                        cursor[u] += 1;
                    }
                }
            }
            if path.len() == 0 {
                send = false;
            } else {
                let mut delta = residual[path[0]][path[1]];
                for i in 1..path.len() {
                    let u = path[i-1];
                    let v = path[i];
                    if residual[u][v] < delta { delta = residual[u][v]; }
                }
                for i in 1..path.len() {
                    let u = path[i-1];
                    let v = path[i];
                    residual[u][v] -= delta;
                    residual[v][u] += delta;
                }
                total += delta;
                println!("経路 {:?}　追加 {}　流量 {}", path, delta, total);
            }
        }
    }
    println!("最大流 = {}", total);
}
