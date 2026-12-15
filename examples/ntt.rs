fn main() {
    // 長さ 8、法 17、原始 8 乗根 9
    let input=[1,2,3,4,0,0,0,0];
    let mut a=vec![0;8];
    let mut stages=vec![vec![0;8];4];
    for i in 0..8 {
        let rev=(i%2)*4+((i/2)%2)*2+i/4;
        a[rev]=(input[i]%17+17)%17;
        stages[0][rev]=a[rev];
    }
    let mut width=2;
    for stage in 1..4 {
        let mut root=1;
        for k in 0..8/width { root=root*9%17; }
        let mut start=0;
        while start<8 {
            let mut w=1;
            for j in 0..width/2 {
                let u=start+j;
                let v=u+width/2;
                let top=a[u];
                let bottom=a[v]*w%17;
                a[u]=(top+bottom)%17;
                a[v]=(top-bottom+17)%17;
                stages[stage][u]=a[u];
                stages[stage][v]=a[v];
                w=w*root%17;
            }
            start+=width;
        }
        width*=2;
    }
    println!("変換 {:?}",a);
}
