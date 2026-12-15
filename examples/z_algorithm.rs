fn main() {
    // 同じ整数は同じ文字。先頭と一致する長さを計算
    let text = [1,2,1,2,1,3,1,2,1,2,1];
    let n = text.len();
    let mut z = vec![0; n];
    let mut left = 0;
    let mut right = 0;
    if n > 0 { z[0] = n; }
    for i in 1..n {
        if i < right {
            z[i] = z[i-left];
            if z[i] > right-i { z[i] = right-i; }
        }
        while i+z[i] < n && text[z[i]] == text[i+z[i]] {
            z[i] += 1;
        }
        if i+z[i] > right {
            left = i;
            right = i+z[i];
        }
    }
    println!("Z = {:?}", z);
}
