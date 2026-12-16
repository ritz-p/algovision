fn area(ax:i32,ay:i32,bx:i32,by:i32,cx:i32,cy:i32)->i32 {
    (bx-ax)*(cy-ay)-(by-ay)*(cx-ax)
}
fn main() {
    // 反時計回りの狭義凸多角形
    let points=[[0,1],[2,0],[6,1],[7,4],[4,6],[1,5]];
    let n=points.len();
    let mut j=1;
    let mut best=-1;
    let mut a=0;
    let mut b=0;
    for i in 0..n {
        let u=(i+1)%n;
        loop {
            let k=(j+1)%n;
            let x=area(points[i][0],points[i][1],points[u][0],points[u][1],points[j][0],points[j][1]);
            let y=area(points[i][0],points[i][1],points[u][0],points[u][1],points[k][0],points[k][1]);
            if y<=x { break; }
            j=k;
        }
        for t in 0..2 {
            let p=(i+t)%n;
            let dx=points[p][0]-points[j][0];
            let dy=points[p][1]-points[j][1];
            let dist=dx*dx+dy*dy;
            if dist>best { best=dist; a=p; b=j; }
        }
    }
    println!("直径の二乗 {} / 頂点 {} と {}",best,a,b);
}
