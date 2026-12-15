fn main() {
    // 4 要素の零配列。更新位置と加算する値
    let ops=[[1,5],[3,7],[1,-2]];
    let mut roots=vec![0];
    let mut sum=vec![0];
    let mut left=vec![0];
    let mut right=vec![0];
    for t in 0..ops.len() {
        let pos=ops[t][0];
        let delta=ops[t][1];
        let mut old=roots[t];
        let mut lo=0;
        let mut hi=4;
        roots.push(sum.len());
        loop {
            // 更新経路だけ複製し、もう片側は以前の子を共有する
            let node=sum.len();
            sum.push(sum[old]+delta);
            left.push(left[old]);
            right.push(right[old]);
            if hi-lo==1 { break; }
            let mid=(lo+hi)/2;
            if pos<mid {
                left[node]=node+1;
                old=left[old];
                hi=mid;
            } else {
                right[node]=node+1;
                old=right[old];
                lo=mid;
            }
        }
    }
    let mut totals=Vec::new();
    for i in 0..roots.len() { totals.push(sum[roots[i]]); }
    println!("各版の和 {:?}",totals);
}
