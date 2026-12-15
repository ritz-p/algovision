fn main() {
    // 拡大係数行列。整数解を持つ正則な系を想定
    let mut a=[[0,2,1,7],[1,1,1,6],[2,1,-1,1]];
    let n=a.len();
    for k in 0..n {
        let mut pivot=k;
        while pivot<n && a[pivot][k]==0 { pivot+=1; }
        if pivot==n { println!("一意な解なし"); return; }
        if pivot!=k {
            for j in 0..n+1 {
                let tmp=a[k][j];
                a[k][j]=a[pivot][j];
                a[pivot][j]=tmp;
            }
        }
        for i in k+1..n {
            let factor=a[i][k];
            for j in k..n+1 {
                a[i][j]=a[k][k]*a[i][j]-factor*a[k][j];
            }
        }
    }
    let mut solution=vec![0;n];
    let mut row=n;
    while row>0 {
        row-=1;
        let mut rhs=a[row][n];
        for j in row+1..n { rhs-=a[row][j]*solution[j]; }
        if rhs%a[row][row]!=0 { println!("整数解なし"); return; }
        solution[row]=rhs/a[row][row];
    }
    println!("解 {:?}",solution);
}
