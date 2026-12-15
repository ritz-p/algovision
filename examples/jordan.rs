fn main() {
    // 素数 p を法として拡大係数行列を掃き出す
    let mut a=[[0,1,1,5],[1,1,0,3],[1,0,1,4]];
    let p=7;
    let n=a.len();
    let mut rank=0;
    for col in 0..n {
        let mut pivot=rank;
        while pivot<n && a[pivot][col]==0 { pivot+=1; }
        if pivot==n { continue; }
        for k in 0..=n {
            let tmp=a[pivot][k];
            a[pivot][k]=a[rank][k];
            a[rank][k]=tmp;
        }
        let mut inv=1;
        while (a[rank][col]*inv)%p!=1 { inv+=1; }
        for k in 0..=n { a[rank][k]=(a[rank][k]*inv)%p; }
        for i in 0..n {
            if i==rank { continue; }
            let factor=a[i][col];
            for j in 0..=n { a[i][j]=(a[i][j]+p*p-factor*a[rank][j])%p; }
        }
        rank+=1;
    }
    let mut solution=vec![];
    if rank==n {
        for i in 0..n { solution.push(a[i][n]); }
    }
    println!("階数 {} / 一意解 {:?}",rank,solution);
}
