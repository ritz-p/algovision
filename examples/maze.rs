// @viz maze wall current=u distance=dist path=path frontier=q goal=goal
fn main() {
    let wall = [
        [0,0,0,1,0,0,0],
        [0,1,0,1,0,1,0],
        [0,1,0,0,0,1,0],
        [1,0,1,1,0,1,0],
        [0,0,0,1,0,0,0],
    ];
    let w = wall[0].len();
    let h = wall.len();
    let goal = h * w - 1;
    let mut dist = vec![-1; h * w];
    let mut prev = vec![0; h * w];
    let mut q = vec![];
    if wall[0][0] == 0 {
        q.push(0);
        dist[0] = 0;
    }
    while q.len() > 0 && dist[goal] < 0 {
        let u = q.remove(0);
        let y = u / w;
        let x = u % w;
        for dir in 0..4 {
            let mut v = u;
            if dir == 0 && x + 1 < w { v += 1; }
            if dir == 1 && y + 1 < h { v += w; }
            if dir == 2 && x > 0 { v -= 1; }
            if dir == 3 && y > 0 { v -= w; }
            if wall[v / w][v % w] == 0 && dist[v] < 0 {
                dist[v] = dist[u] + 1;
                prev[v] = u;
                q.push(v);
            }
        }
    }
    let mut path = vec![];
    if dist[goal] >= 0 {
        let mut node = goal;
        while node != 0 {
            path.push(node);
            node = prev[node];
        }
        path.push(0);
    }
    println!("最短距離 = {}", dist[goal]);
}
