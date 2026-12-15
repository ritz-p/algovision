fn main() {
    // 記号間に区切りを入れ、偶数長も同じ方法で処理
    let text = [1,2,2,1,3,1,2,2,1,4];
    let mut seq = vec![-1];
    for i in 0..text.len() {
        seq.push(text[i]);
        seq.push(-1);
    }
    let n = seq.len();
    let mut radius = vec![0;n];
    let mut center = 0;
    let mut right = 0;
    let mut best = 0;
    for i in 0..n {
        if i<right {
            radius[i] = radius[2*center-i];
            if radius[i]>right-i { radius[i] = right-i; }
        }
        while i>radius[i] && i+radius[i]+1<n && seq[i-radius[i]-1]==seq[i+radius[i]+1] {
            radius[i] += 1;
        }
        if i+radius[i]>right {
            center = i;
            right = i+radius[i];
        }
        if radius[i]>radius[best] { best = i; }
    }
    println!("開始 {}　最長回文の長さ {}",(best-radius[best])/2,radius[best]);
}
