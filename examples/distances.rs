fn main() {
    let parent=[-1,0,0,1,1,2,5];
    let n=parent.len();
    let mut size=vec![1;n];
    let mut down=vec![0;n];
    for j in 1..n {
        let u=n-j;
        let p=parent[u];
        down[p]+=down[u]+size[u];
        size[p]+=size[u];
    }
    let mut total=vec![0;n];
    total[0]=down[0];
    for u in 1..n {
        total[u]=total[parent[u]]+n-2*size[u];
    }
    println!("距離和 {:?}",total);
}
