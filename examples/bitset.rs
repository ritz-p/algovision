fn main() {
    let data=[2,5,3,6];
    let target=11;
    let mut mask=1;
    let mut rows=vec![vec![0;18];data.len()+1];
    rows[0][0]=1;
    for i in 0..data.len() {
        let shifted=mask<<data[i];
        mask=mask | shifted;
        for j in 0..18 { rows[i+1][j]=(mask>>j) & 1; }
    }
    println!("到達 {}",rows[data.len()][target]==1);
}
