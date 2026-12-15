fn main() {
    // 葉の数は 2 の累乗。1 始まりの完全二分木
    let data = [3, 1, 4, 1, 5, 9, 2, 6];
    let n = data.len();
    let mut tree = vec![0; 2*n];
    let mut lazy = vec![0; 2*n];
    let mut left = vec![0; 2*n];
    let mut right = vec![0; 2*n];
    right[1] = n;
    for p in 1..n {
        let mid = (left[p]+right[p])/2;
        left[2*p] = left[p];
        right[2*p] = mid;
        left[2*p+1] = mid;
        right[2*p+1] = right[p];
    }
    for i in 0..n { tree[n+i] = data[i]; }
    let mut k = n-1;
    while k > 0 {
        tree[k] = tree[2*k]+tree[2*k+1];
        k -= 1;
    }
    // [0,6) に 3 を加え、続けて [2,7) の合計を取得
    let starts = [0,2];
    let ends = [6,7];
    let mut total = 0;
    for op in 0..2 {
        let lo = starts[op];
        let hi = ends[op];
        let mut stack = vec![1];
        while stack.len() > 0 {
            let p = stack.remove(stack.len()-1);
            let l = left[p];
            let r = right[p];
            if lo <= l && r <= hi {
                if op == 0 {
                    tree[p] += 3*(r-l);
                    if p < n { lazy[p] += 3; }
                } else {
                    total += tree[p];
                }
            } else if l < hi && lo < r && p < n {
                // 部分的に重なるときだけ保留分を子へ伝播
                if lazy[p] != 0 {
                    for c in 2*p..=2*p+1 {
                        tree[c] += lazy[p]*(right[c]-left[c]);
                        if c < n { lazy[c] += lazy[p]; }
                    }
                    lazy[p] = 0;
                }
                stack.push(2*p+1);
                stack.push(2*p);
            }
        }
        k = n-1;
        while k > 0 {
            tree[k] = tree[2*k]+tree[2*k+1]+lazy[k]*(right[k]-left[k]);
            k -= 1;
        }
    }
    println!("区間和 = {}", total);
}
