fn main() {
    let points=[[2,2],[12,1],[16,8],[8,11],[3,8],[8,5]];
    let n=points.len();
    let mut faces=Vec::new();
    for i in 0..n {
        for j in i+1..n {
            for k in j+1..n {
                let x=points[i][0];
                let y=points[i][1];
                let a=points[j][0]-x;
                let b=points[j][1]-y;
                let c=points[k][0]-x;
                let d=points[k][1]-y;
                let det=2*(a*d-b*c);
                if det==0 { continue; }
                // 外心を det 倍して整数で比較
                let u=(a*a+b*b)*d-(c*c+d*d)*b;
                let v=(c*c+d*d)*a-(a*a+b*b)*c;
                let mut empty=true;
                for q in 0..n {
                    if q==i || q==j || q==k { continue; }
                    let dx=(points[q][0]-x)*det-u;
                    let dy=(points[q][1]-y)*det-v;
                    if dx*dx+dy*dy<u*u+v*v { empty=false; break; }
                }
                if empty { faces.push(i); faces.push(j); faces.push(k); }
            }
        }
    }
    println!("三角形 {} {:?}",faces.len()/3,faces);
}
