fn main() {
    // 1 始まり。幅は添字を割り切る最大の 2 の累乗
    let data = [3, 1, 4, 1, 5, 9, 2, 6];
    let n = data.len();
    let mut tree = vec![0; n+1];
    let mut width = vec![1; n+1];
    for i in 1..=n {
        while i % (width[i]*2) == 0 { width[i] *= 2; }
    }
    for i in 1..=n {
        let mut p = i;
        while p <= n {
            tree[p] += data[i-1];
            p += width[p];
        }
    }
    // 3 番目に 6 を加算
    let mut p = 3;
    while p <= n {
        tree[p] += 6;
        p += width[p];
    }
    // 先頭 6 個の合計
    p = 6;
    let mut total = 0;
    while p > 0 {
        total += tree[p];
        p -= width[p];
    }
    println!("先頭 6 個の合計 = {}", total);
}
