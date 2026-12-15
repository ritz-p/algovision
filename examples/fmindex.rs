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
    let pattern=[1,3,1];
    let mut occ=vec![vec![0;n+1];4];
    let mut start=vec![0;4];
    for c in 0..4 {
        for i in 0..n {
            occ[c][i+1]=occ[c][i];
            if last[i]==c { occ[c][i+1]+=1; }
            if last[i]<c { start[c]+=1; }
        }
    }
    let mut l=0;
    let mut r=n;
    let mut k=pattern.len();
    while k>0 && l<r {
        k-=1;
        let c=pattern[k];
        l=start[c]+occ[c][l];
        r=start[c]+occ[c][r];
    }
    println!("一致 {} 件 / SA[{}..{}]",r-l,l,r);
}
