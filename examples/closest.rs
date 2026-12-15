fn main() {
    // 2 点以上。距離の二乗で比較
    let pts = [[0,1],[1,5],[3,2],[4,6],[5,3],[6,2],[8,5],[9,0]];
    let mut best = -1;
    let mut a = -1;
    let mut b = -1;
    for i in 0..pts.len() {
        for j in i+1..pts.len() {
            let dx = pts[i][0]-pts[j][0];
            let dy = pts[i][1]-pts[j][1];
            let squared = dx*dx+dy*dy;
            if best<0 || squared<best {
                best = squared;
                a = i;
                b = j;
            }
        }
    }
    println!("最近点対 {} と {}　距離の二乗 {}",a,b,best);
}
