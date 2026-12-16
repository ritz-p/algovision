fn main() {
    let mut a = [[2, 1, 0, 4], [1, 2, 1, 1], [0, 1, 1, 5]];
    let p = 7;
    let n = a.len();
    let mut inv = vec![];
    let mut solution = vec![];
    for j in 0..n {
        let mut r = j;
        while r < n && a[r][j] == 0 {
            r += 1;
        }
        if r == n {
            break;
        }
        let mut x = 1;
        while x < p && a[r][j] * x % p != 1 {
            x += 1;
        }
        if x == p {
            break;
        }
        inv.push(x);
        for k in j..=n {
            let tmp = a[r][k];
            a[r][k] = a[j][k];
            a[j][k] = tmp * x % p;
        }
        for i in 0..n {
            if i != j {
                let scale = a[i][j];
                for k in j..=n {
                    a[i][k] = (a[i][k] + p * p - scale * a[j][k]) % p;
                }
            }
        }
    }
    if inv.len() == n {
        for i in 0..n {
            solution.push(a[i][n]);
        }
        println!("解 {:?}", solution);
    } else {
        println!("一意解なし");
    }
}
