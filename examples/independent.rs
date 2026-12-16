fn main() {
    let edges=[[0,1,0,0,1],[1,0,1,0,0],[0,1,0,1,0],[0,0,1,0,0],[1,0,0,1,0]];
    let n=edges.len();
    let mut best=0;
    let mut answer=0;
    for mask in 1..(1<<n) {
        let mut size=0;
        let mut ok=true;
        for i in 0..n {
            if ((mask>>i)&1)==0 { continue; }
            size+=1;
            for j in 0..i {
                if edges[i][j]!=0 && ((mask>>j)&1)!=0 { ok=false; }
            }
        }
        if ok && size>best { best=size; answer=mask; }
    }
    println!("最大サイズ {} / ビット集合 {}",best,answer);
}
