fn main() {
    // 非負整数列。ハッシュ一致後に各文字も確認
    let text = [1,2,1,2,1,3,1,2,1,2,1];
    let pattern = [1,2,1];
    let base = 31;
    let modulus = 101;
    let n = text.len();
    let m = pattern.len();
    let mut hits = vec![];
    let mut target = 0;
    let mut hash = 0;
    let mut power = 1;
    if m > 0 && m <= n {
        for i in 0..m {
            target = (target*base+pattern[i])%modulus;
            hash = (hash*base+text[i])%modulus;
            if i+1 < m { power = (power*base)%modulus; }
        }
        for start in 0..=n-m {
            if start > 0 {
                let old = (text[start-1]*power)%modulus;
                hash = ((hash+modulus-old)*base+text[start+m-1])%modulus;
            }
            if hash == target {
                let mut equal = true;
                for j in 0..m {
                    if text[start+j] != pattern[j] { equal = false; }
                }
                if equal { hits.push(start); }
            }
        }
    }
    println!("一致位置 = {:?}", hits);
}
