fn main() {
    // 周期 p で等しい位置が連続する極大区間。最小周期だけを採用
    let text=[1,2,1,2,1,2,3,3,3,1,2,1,2];
    let n=text.len();
    let mut start=vec![];
    let mut end=vec![];
    let mut periods=vec![];
    for p in 1..=(n/2) {
        let mut i=0;
        while i+p<n {
            if text[i]!=text[i+p] { i+=1; continue; }
            let l=i;
            while i+p<n && text[i]==text[i+p] { i+=1; }
            let r=i+p;
            if r-l<2*p { continue; }
            let mut minimal=true;
            for q in 1..p {
                let mut j=l;
                while j+q<r && text[j]==text[j+q] { j+=1; }
                if j+q==r { minimal=false; break; }
            }
            if minimal { start.push(l); end.push(r); periods.push(p); }
        }
    }
    println!("開始 {:?} / 終端 {:?} / 周期 {:?}",start,end,periods);
}
