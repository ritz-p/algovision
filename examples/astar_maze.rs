fn main() {
    // 四方向に移動。右下までのマンハッタン距離を使う。
    let wall = [
        [0,0,0,1,0,0,0],
        [0,1,0,1,0,1,0],
        [0,1,0,0,0,1,0],
        [1,0,1,1,0,1,0],
        [0,0,0,1,0,0,0],
    ];
    let w = wall[0].len();
    let h = wall.len();
    let n = h * w;
    let goal = n - 1;
    let mut estimate = vec![0; n];
    for i in 0..n {
        estimate[i] = (h - 1 - i / w) + (w - 1 - i % w);
    }
    let mut dist = vec![-1; n];
    let mut seen = vec![0; n];
    let mut prev = vec![0; n];
    let mut open = vec![];
    if wall[0][0] == 0 {
        open.push(0);
        dist[0] = 0;
    }

    while open.len() > 0 && seen[goal] == 0 {
        // 候補から g + h が最小の頂点を選ぶ
        let mut best = 0;
        for k in 1..open.len() {
            let a = open[k];
            let b = open[best];
            if dist[a] + estimate[a] < dist[b] + estimate[b] {
                best = k;
            }
        }
        let u = open.remove(best);
        seen[u] = 1;
        if u != goal {
            let x = u % w;
            let y = u / w;
            for dir in 0..4 {
                let mut v = u;
                if dir == 0 && x + 1 < w { v += 1; }
                if dir == 1 && y + 1 < h { v += w; }
                if dir == 2 && x > 0 { v -= 1; }
                if dir == 3 && y > 0 { v -= w; }
                if wall[v / w][v % w] == 0 && seen[v] == 0 {
                    let next = dist[u] + 1;
                    if dist[v] < 0 || next < dist[v] {
                        if dist[v] < 0 { open.push(v); }
                        dist[v] = next;
                        prev[v] = u;
                    }
                }
            }
        }
    }

    let mut path = vec![];
    if seen[goal] == 1 {
        let mut node = goal;
        while node != 0 {
            path.push(node);
            node = prev[node];
        }
        path.push(0);
    }
    println!("最短距離 = {}", dist[goal]);
}
