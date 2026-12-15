fn main() {
    // 同じ数字は同じ文字。接尾辞を辞書順に挿入する
    let text = [2,1,3,1,3,1];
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
    let mut rank=vec![0;n];
    for i in 0..n { rank[sa[i]]=i; }
    let mut lcp=vec![0;n];
    let mut h=0;
    for i in 0..n {
        let r=rank[i];
        if r==0 { h=0; continue; }
        let j=sa[r-1];
        while i+h<n && j+h<n && text[i+h]==text[j+h] { h+=1; }
        lcp[r]=h;
        if h>0 { h-=1; }
    }
    println!("SA {:?} LCP {:?}",sa,lcp);
}
