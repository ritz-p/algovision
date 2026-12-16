fn main() {
    let mut a=[[0,2,1],[3,1,2],[1,0,4]];
    let n=a.len();
    let mut sign=1;
    let mut prev=1;
    let mut pivots=vec![];
    for k in 0..(n-1) {
        let mut p=k;
        while p<n && a[p][k]==0 { p+=1; }
        if p==n { sign=0; break; }
        if p!=k {
            for j in 0..n {
                let tmp=a[p][j];
                a[p][j]=a[k][j];
                a[k][j]=tmp;
            }
            sign=0-sign;
        }
        let pivot=a[k][k];
        pivots.push(pivot);
        for i in (k+1)..n {
            for j in (k+1)..n {
                a[i][j]=(a[i][j]*pivot-a[i][k]*a[k][j])/prev;
            }
            a[i][k]=0;
        }
        prev=pivot;
    }
    let det=sign*a[n-1][n-1];
    println!("行列式 {}",det);
}
