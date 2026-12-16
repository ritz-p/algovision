fn main() {
    let mut a = [[0, 1, 2, 3], [1, 2, 0, 4], [2, 5, 2, 11]];
    let mut rank = 0;
    let mut pivots = vec![];
    for j in 0..4 {
        let mut p = rank;
        while p < a.len() && a[p][j] == 0 {
            p += 1;
        }
        if p == a.len() {
            continue;
        }
        for k in j..4 {
            let tmp = a[p][k];
            a[p][k] = a[rank][k];
            a[rank][k] = tmp;
        }
        for i in rank + 1..a.len() {
            let v = a[i][j];
            for k in j..4 {
                a[i][k] = a[i][k] * a[rank][j] - v * a[rank][k];
            }
        }
        pivots.push(j);
        rank += 1;
    }
    println!("階数 {}", rank);
}
