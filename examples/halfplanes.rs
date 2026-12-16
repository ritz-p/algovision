fn main() {
    // ax+by ≤ c。交差は有界な領域
    let planes=[[-1,0,0],[0,-1,0],[1,0,6],[0,1,5],[1,1,8],[-1,2,7]];
    let n=planes.len();
    let mut xs=vec![];
    let mut ys=vec![];
    let mut ds=vec![];
    for i in 0..n {
        for j in 0..i {
            let mut d=planes[i][0]*planes[j][1]-planes[j][0]*planes[i][1];
            if d==0 { continue; }
            let mut x=planes[i][2]*planes[j][1]-planes[j][2]*planes[i][1];
            let mut y=planes[i][0]*planes[j][2]-planes[j][0]*planes[i][2];
            if d<0 { d=0-d; x=0-x; y=0-y; }
            let mut ok=true;
            for k in 0..n {
                if planes[k][0]*x+planes[k][1]*y>planes[k][2]*d { ok=false; break; }
            }
            for t in 0..ds.len() {
                if xs[t]*d==x*ds[t] && ys[t]*d==y*ds[t] { ok=false; break; }
            }
            if ok { xs.push(x); ys.push(y); ds.push(d); }
        }
    }
    println!("交差領域の頂点数 {}",ds.len());
}
