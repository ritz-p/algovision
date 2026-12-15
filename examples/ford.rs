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
        // 深さ優先で 1 本の増加経路を探索
        let mut used = vec![0; n];
        used[0] = 1;
        let mut cursor = vec![0; n];
        path = vec![0];
        while path.len() > 0 && path[path.len()-1] != sink {
            let u = path[path.len()-1];
            if cursor[u] == n {
                path.pop();
            } else {
                let v = cursor[u];
                if residual[u][v] > 0 && used[v] == 0 {
                    path.push(v);
                    used[v] = 1;
                } else {
                    cursor[u] += 1;
                }
            }
        }
        if path.len() == 0 {
            running = false;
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
    println!("最大流 = {}", total);
}
