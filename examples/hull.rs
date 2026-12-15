fn main() {
    // 辞書順に並べた相異なる点。上側と下側を順に作る
    let pts = [[0,2],[1,5],[2,1],[3,3],[4,6],[5,2],[6,4],[7,1],[8,3]];
    let n = pts.len();
    let mut hull = vec![];
    let mut base = 0;
    for pass in 0..2 {
        for i in 0..n {
            let mut c = i;
            if pass == 1 { c = n-1-i; }
            let mut check = true;
            while hull.len()>=base+2 && check {
                let a = hull[hull.len()-2];
                let b = hull[hull.len()-1];
                let cross = (pts[b][0]-pts[a][0])*(pts[c][1]-pts[a][1])-(pts[b][1]-pts[a][1])*(pts[c][0]-pts[a][0]);
                if cross<=0 { hull.pop(); }
                else { check = false; }
            }
            hull.push(c);
        }
        if n>1 || (n==1 && pass==0) { hull.pop(); }
        base = hull.len();
    }
    println!("凸包の頂点 = {:?}",hull);
}
