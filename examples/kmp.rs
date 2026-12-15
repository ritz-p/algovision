fn main() {
    // 同じ整数を同じ文字として扱う。重なる一致も列挙
    let text = [1, 2, 1, 2, 1, 2, 1, 3, 1, 2, 1];
    let pattern = [1, 2, 1];
    let mut prefix = vec![0; pattern.len()];
    let mut k = 0;
    for i in 1..pattern.len() {
        while k > 0 && pattern[i] != pattern[k] {
            k = prefix[k-1];
        }
        if pattern[i] == pattern[k] { k += 1; }
        prefix[i] = k;
    }
    let mut matches = vec![];
    let mut j = 0;
    for i in 0..text.len() {
        while j > 0 && text[i] != pattern[j] {
            j = prefix[j-1];
        }
        if pattern.len() > 0 && text[i] == pattern[j] { j += 1; }
        if j == pattern.len() && j > 0 {
            matches.push(i + 1 - j);
            j = prefix[j-1];
        }
    }
    println!("一致位置 = {:?}", matches);
}
