fn main() {
    let cap=[[0,5,4,0,0],[0,0,2,3,1],[0,0,0,2,3],[0,0,0,0,6],[0,0,0,0,0]];
    let n=cap.len();
    let goal=n-1;
    let mut res=vec![vec![0;n];n];
    for i in 0..n { for j in 0..n { res[i][j]=cap[i][j]; } }
    let mut height=vec![0;n];
    let mut excess=vec![0;n];
    height[0]=n;
    for v in 1..n {
        excess[v]=res[0][v];
        excess[0]-=excess[v];
        res[v][0]+=excess[v];
        res[0][v]=0;
    }
    loop {
        let mut u=1;
        while u<goal && excess[u]==0 { u+=1; }
        if u==goal { break; }
        let mut lowest=999;
        let mut sent=false;
        for v in 0..n {
            if res[u][v]<=0 { continue; }
            if height[v]<lowest { lowest=height[v]; }
            if height[u]==height[v]+1 {
                let mut delta=excess[u];
                if delta>res[u][v] { delta=res[u][v]; }
                res[u][v]-=delta;
                res[v][u]+=delta;
                excess[u]-=delta;
                excess[v]+=delta;
                sent=true;
                break;
            }
        }
        if !sent { height[u]=lowest+1; }
    }
    println!("最大流 {}",excess[goal]);
}
