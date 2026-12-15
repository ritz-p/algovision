fn main() {
    // 0 から末尾まで。逆辺の単価は正方向の符号を反転
    let capacity = [[0,2,2,0],[0,0,1,2],[0,0,0,2],[0,0,0,0]];
    let cost = [[0,1,4,0],[-1,0,1,4],[-4,-1,0,1],[0,-4,-1,0]];
    let n = capacity.len();
    let mut residual = capacity;
    let sink = n-1;
    let demand = 3;
    let mut total = 0;
    let mut price = 0;
    let mut path = vec![];
    let mut running = true;
    while running && total < demand {
        let mut dist = vec![99999;n];
        let mut prev = vec![-1;n];
        dist[0] = 0;
        // 負の逆辺も考慮して最短路を求める
        for pass in 1..n {
            for u in 0..n {
                if dist[u] < 99999 {
                    for v in 0..n {
                        if residual[u][v] > 0 {
                            let alt = dist[u] + cost[u][v];
                            if alt < dist[v] {
                                dist[v] = alt;
                                prev[v] = u;
                            }
                        }
                    }
                }
            }
        }
        running = prev[sink] >= 0;
        if running {
            let mut v = sink;
            let mut delta = demand-total;
            path = vec![sink];
            while v != 0 {
                let u = prev[v];
                path.push(u);
                if residual[u][v] < delta { delta = residual[u][v]; }
                v = u;
            }
            for j in 0..path.len()/2 { path.swap(j,path.len()-1-j); }
            for i in 1..path.len() {
                let u = path[i-1];
                let v = path[i];
                residual[u][v] -= delta;
                residual[v][u] += delta;
            }
            total += delta;
            price += delta * dist[sink];
            println!("経路 {:?}　単価 {}　累計 {}",path,dist[sink],price);
        }
    }
    println!("流量 {}　費用 {}",total,price);
}
