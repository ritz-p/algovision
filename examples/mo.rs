fn main() {
    let data=[1,2,1,3,2,4,4,3,1];
    let queries=[[4,9],[0,5],[2,4],[3,8]];
    let mut width=1;
    while width*width<data.len() { width+=1; }
    let mut order=vec![];
    for i in 0..queries.len() {
        order.push(i);
        let mut j=i;
        while j>0 {
            let a=order[j-1];
            let b=order[j];
            let x=queries[a][0]/width;
            let y=queries[b][0]/width;
            if x<y || (x==y && queries[a][1]<=queries[b][1]) { break; }
            order.swap(j-1,j);
            j-=1;
        }
    }
    let mut freq=vec![0;data.len()+1];
    let mut ans=vec![0;queries.len()];
    let mut l=0;
    let mut r=0;
    let mut kinds=0;
    for q in order {
        let a=queries[q][0];
        let b=queries[q][1];
        while l>a || r<b {
            let mut i=r;
            if l>a { l-=1; i=l; } else { r+=1; }
            if freq[data[i]]==0 { kinds+=1; }
            freq[data[i]]+=1;
        }
        while l<a || r>b {
            let mut i=l;
            if l<a { l+=1; } else { r-=1; i=r; }
            freq[data[i]]-=1;
            if freq[data[i]]==0 { kinds-=1; }
        }
        ans[q]=kinds;
    }
    println!("異なる値の数 {:?}",ans);
}
