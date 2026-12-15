fn main() {
    // 同じ数字は同じ文字。接尾辞を辞書順に挿入する
    let text = [2,1,3,1,3,1,0];
    let n = text.len();
    let mut sa = vec![];
    for i in 0..n {
        sa.push(i);
        let mut j = i;
        let mut moving = true;
        while j>0 && moving {
            let a = sa[j-1];
            let b = sa[j];
            let mut k = 0;
            while a+k<n && b+k<n && text[a+k]==text[b+k] { k += 1; }
            if b+k==n || (a+k<n && text[b+k]<text[a+k]) {
                sa.swap(j-1,j);
                j -= 1;
            } else { moving = false; }
        }
    }
    let mut last=vec![];
    for i in 0..n { last.push(text[(sa[i]+n-1)%n]); }
    println!("BWT {:?}",last);
}
