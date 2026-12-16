fn main() {
    let text = [1, 2, 1, 2, 1, 3, 1, 2, 1];
    let pattern = [1, 2, 1];
    let mut joined = vec![];
    for i in 0..pattern.len() {
        joined.push(pattern[i]);
    }
    joined.push(-1);
    for i in 0..text.len() {
        joined.push(text[i]);
    }
    let n = joined.len();
    let mut z = vec![0; n];
    let mut l = 0;
    let mut r = 0;
    let mut hit = vec![];
    for i in 1..n {
        if i < r {
            z[i] = z[i - l];
            if z[i] > r - i {
                z[i] = r - i;
            }
        }
        while i + z[i] < n && joined[z[i]] == joined[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            l = i;
            r = i + z[i];
        }
        if i > pattern.len() && z[i] == pattern.len() {
            hit.push(i - pattern.len() - 1);
        }
    }
    println!("一致 {:?}", hit);
}
