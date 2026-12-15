fn main() {
    // 葉の数は 2 の累乗
    let data = [3, 1, 4, 1, 5, 9, 2, 6];
    let n = data.len();
    let mut tree = vec![0; 2*n-1];
    for i in 0..n { tree[n-1+i] = data[i]; }
    let mut p = n - 1;
    while p > 0 {
        p -= 1;
        tree[p] = tree[2*p+1] + tree[2*p+2];
    }
    // 3 番目の要素を更新
    let index = 2;
    p = n - 1 + index;
    tree[p] = 10;
    while p > 0 {
        p = (p-1)/2;
        tree[p] = tree[2*p+1] + tree[2*p+2];
    }
    // 半開区間 [1, 6) の合計
    let mut l = 1 + n;
    let mut r = 6 + n;
    let mut total = 0;
    while l < r {
        if l % 2 == 1 {
            total += tree[l-1];
            l += 1;
        }
        if r % 2 == 1 {
            r -= 1;
            total += tree[r-1];
        }
        l /= 2;
        r /= 2;
    }
    println!("区間和 = {}", total);
}
