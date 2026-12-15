fn main() {
    // 末尾 3 は一意の終端記号
    let text=[1,0,2,0,2,0,3];
    let n=text.len();
    let mut parent=vec![-1];
    let mut start=vec![0];
    let mut end=vec![0];
    let mut leaf=vec![-1];
    for suffix in 0..n {
        let mut node=0;
        let mut pos=suffix;
        while pos<n {
            let mut child=-1;
            for j in 1..parent.len() {
                if parent[j]==node && text[start[j]]==text[pos] { child=j; break; }
            }
            if child<0 { break; }
            let mut k=start[child];
            while k<end[child] && text[k]==text[pos] { k+=1; pos+=1; }
            if k==end[child] { node=child; }
            else {
                // 部分一致した辺を途中で分割
                let mid=parent.len();
                parent.push(node);
                start.push(start[child]);
                end.push(k);
                leaf.push(-1);
                parent[child]=mid;
                start[child]=k;
                node=mid;
                break;
            }
        }
        if pos<n {
            parent.push(node);
            start.push(pos);
            end.push(n);
            leaf.push(suffix);
        }
    }
    println!("節点 {} 葉 {:?}",parent.len(),leaf);
}
