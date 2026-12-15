fn main() {
    let text=[0,1,0,1,0,2,0];
    let mut len=vec![-1,0];
    let mut link=vec![0,0];
    let mut from=vec![-1,-1];
    let mut letter=vec![-1,-1];
    let mut go=vec![vec![0;3];text.len()+2];
    let mut last=1;
    for i in 0..text.len() {
        let c=text[i];
        let mut p=last;
        while i-1-len[p]<0 || text[i-1-len[p]]!=c { p=link[p]; }
        if go[p][c]==0 {
            let cur=len.len();
            len.push(len[p]+2);
            from.push(p);
            letter.push(c);
            go[p][c]=cur;
            let mut to=1;
            if len[cur]>1 {
                let mut q=link[p];
                while i-1-len[q]<0 || text[i-1-len[q]]!=c { q=link[q]; }
                to=go[q][c];
            }
            link.push(to);
        }
        last=go[p][c];
    }
    println!("異なる回文 {}",len.len()-2);
}
