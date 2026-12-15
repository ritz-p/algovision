fn augment(u:i32, n:i32, edge:&[i32], level:&mut Vec<i32>, left:&mut Vec<i32>, right:&mut Vec<i32>, limit:i32) -> bool {
    for v in 0..n {
        if edge[u*n+v]==0 { continue; }
        let prev=right[v];
        if (prev<0 && level[u]+1==limit) ||
           (prev>=0 && level[prev]==level[u]+1 && augment(prev,n,edge,level,left,right,limit)) {
            left[u]=v;
            right[v]=u;
            return true;
        }
    }
    level[u]=999;
    false
}
fn main() {
    // 左右各 4 頂点、行優先
    let edge=vec![1,1,0,0, 1,0,0,0, 0,1,1,1, 0,0,1,0];
    let n=4;
    let mut left=vec![-1;n];
    let mut right=vec![-1;n];
    let mut count=0;
    loop {
        let mut level=vec![999;n];
        let mut q=Vec::new();
        let mut limit=999;
        for i in 0..n {
            if left[i]<0 { level[i]=0; q.push(i); }
        }
        while q.len()>0 {
            let u=q.remove(0);
            if level[u]>=limit { continue; }
            for v in 0..n {
                if edge[u*n+v]==0 { continue; }
                let prev=right[v];
                if prev<0 { limit=level[u]+1; }
                else if level[prev]==999 { level[prev]=level[u]+1; q.push(prev); }
            }
        }
        if limit==999 { break; }
        for i in 0..n {
            if left[i]<0 && augment(i,n,&edge,&mut level,&mut left,&mut right,limit) { count+=1; }
        }
    }
    println!("{} {:?}",count,left);
}
