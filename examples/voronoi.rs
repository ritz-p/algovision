fn main() {
    let points=[[2,2],[12,1],[16,8],[8,11],[3,8],[8,5]];
    let mut owner=vec![vec![-1;19];13];
    let mut area=vec![0;points.len()];
    for y in 0..13 {
        for x in 0..19 {
            let mut nearest=-1;
            let mut best=99999;
            for i in 0..points.len() {
                let dx=x-points[i][0];
                let dy=y-points[i][1];
                let dist=dx*dx+dy*dy;
                if dist<best { best=dist; nearest=i; }
            }
            owner[y][x]=nearest;
            area[nearest]+=1;
        }
    }
    println!("格子点数 {:?}",area);
}
