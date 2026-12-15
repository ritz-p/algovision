fn main() {
    // a=0, b=1, c=2, d=3
    let text=[0,1,0,2,0,1,2,0,1,2];
    let pat=[0,1,2];
    let m=pat.len();
    let mut last=vec![-1;4];
    for i in 0..m { last[pat[i]]=i; }
    let mut hits=Vec::new();
    let mut start=0;
    while start+m<=text.len() {
        let mut j=m-1;
        while j>=0 && pat[j]==text[start+j] { j-=1; }
        let mut shift=1;
        if j<0 { hits.push(start); }
        else {
            let gap=j-last[text[start+j]];
            if gap>1 { shift=gap; }
        }
        start+=shift;
    }
    println!("一致 {:?}",hits);
}
