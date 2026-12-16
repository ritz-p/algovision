fn main() {
    let a = [1, 2, 3, 1, 2, 2, 1];
    let b = [3, 2, 1, 2, 1, 3];
    let n = a.len();
    let m = b.len();
    let off = n + m + 1;
    let mut v = vec![0; 2 * off + 1];
    let mut front = vec![];
    let mut edits = -1;
    for d in 0..=n + m {
        let mut k = 0 - d;
        while k <= d {
            let i = off + k;
            let mut x = v[i - 1] + 1;
            if k == 0 - d || (k != d && v[i - 1] < v[i + 1]) {
                x = v[i + 1];
            }
            let mut y = x - k;
            while x < n && y < m && a[x] == b[y] {
                x += 1;
                y += 1;
            }
            v[i] = x;
            front.push(x);
            front.push(y);
            if x >= n && y >= m {
                edits = d;
                break;
            }
            k += 2;
        }
        if edits >= 0 {
            break;
        }
    }
    println!("最短編集数 {}", edits);
}
