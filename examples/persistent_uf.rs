fn main() {
    // [元の版, 頂点 a, 頂点 b]
    let ops=[[0,0,1],[1,1,2],[1,2,3],[2,3,4]];
    let n=5;
    let mut parent=vec![vec![0;n];ops.len()+1];
    let mut groups=vec![n;ops.len()+1];
    for i in 0..n { parent[0][i]=i; }
    for t in 1..ops.len()+1 {
        let base=ops[t-1][0];
        for i in 0..n { parent[t][i]=parent[base][i]; }
        groups[t]=groups[base];
        let mut a=ops[t-1][1];
        let mut b=ops[t-1][2];
        while parent[t][a]!=a { a=parent[t][a]; }
        while parent[t][b]!=b { b=parent[t][b]; }
        if a!=b { parent[t][b]=a; groups[t]-=1; }
    }
    println!("集合数 {:?}",groups);
}
