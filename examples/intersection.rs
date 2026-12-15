fn main() {
    // 最初の 2 点と後半の 2 点がそれぞれ線分の端点
    let pts = [[0,1],[7,5],[1,6],[6,0]];
    let mut side = vec![];
    for i in 0..4 {
        let a = (i/2)*2;
        let b = a+1;
        let c = (i+2)%4;
        let cross = (pts[b][0]-pts[a][0])*(pts[c][1]-pts[a][1])-(pts[b][1]-pts[a][1])*(pts[c][0]-pts[a][0]);
        side.push(cross);
    }
    // 外接する長方形が離れている場合は、同一直線でも交わらない
    let mut overlap = true;
    for k in 0..2 {
        let a = pts[0][k];
        let b = pts[1][k];
        let c = pts[2][k];
        let d = pts[3][k];
        if (a<c && a<d && b<c && b<d) || (a>c && a>d && b>c && b>d) { overlap = false; }
    }
    let hit = overlap && side[0]*side[1]<=0 && side[2]*side[3]<=0;
    println!("交差 = {}",hit);
}
