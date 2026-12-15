fn main() {
    // [x1,y1,x2,y2] 水平・垂直のみ、端点も含む
    let segments=[[1,3,13,3],[5,1,5,10],[2,8,16,8],[11,4,11,10],[8,0,8,9]];
    let n=segments.len();
    let mut active=vec![0;n];
    let mut hits=Vec::new();
    for x in 0..19 {
        for i in 0..n {
            if segments[i][0]==x && segments[i][1]==segments[i][3] { active[i]=1; }
        }
        for v in 0..n {
            if segments[v][0]!=x || segments[v][2]!=x { continue; }
            for j in 0..n {
                let y=segments[j][1];
                if active[j]==1 && y>=segments[v][1] && y<=segments[v][3] {
                    hits.push(x);
                    hits.push(y);
                }
            }
        }
        for i in 0..n { if segments[i][2]==x { active[i]=0; } }
    }
    println!("交差 {} {:?}",hits.len()/2,hits);
}
