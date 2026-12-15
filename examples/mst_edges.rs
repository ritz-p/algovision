fn main() {
    // 各行は両端と重み。小さい連結グラフで全域木を全列挙
    let edges=[[0,1,1],[1,2,1],[2,0,1],[2,3,2],[1,3,5]];
    let n=4;
    let m=edges.len();
    let mut uses=vec![0;m];
    let mut trees=0;
    let mut best=0;
    for mask in 1..(1<<m) {
        let mut parent=vec![];
        for i in 0..n { parent.push(i); }
        let mut count=0;
        let mut cost=0;
        for i in 0..m {
            if (mask>>i)&1==0 { continue; }
            let mut a=edges[i][0];
            let mut b=edges[i][1];
            while parent[a]!=a { a=parent[a]; }
            while parent[b]!=b { b=parent[b]; }
            if a==b { count=-1; break; }
            parent[a]=b;
            cost+=edges[i][2];
            count+=1;
        }
        if count!=n-1 { continue; }
        if trees==0 || cost<best {
            best=cost;
            trees=0;
            for i in 0..m { uses[i]=0; }
        }
        if cost==best {
            trees+=1;
            for i in 0..m { uses[i]+=(mask>>i)&1; }
        }
    }
    println!("最小費用 {} / {} 本 / 採用回数 {:?}",best,trees,uses);
}
