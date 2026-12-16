fn main() {
    let text=[2,1,2,1,2,1,1,3,1];
    let n=text.len();
    let mut cuts=vec![0];
    let mut i=0;
    while i<n {
        let mut j=i+1;
        let mut k=i;
        while j<n && text[k]<=text[j] {
            if text[k]<text[j] { k=i; } else { k+=1; }
            j+=1;
        }
        let period=j-k;
        while i<=k { i+=period; cuts.push(i); }
    }
    println!("境界 {:?}",cuts);
}
