fn main() {
    let data=[5,1,4,2,6,2,3];
    let l=1;
    let r=6;
    let mut k=3;
    let limit=8;
    let mut roots=vec![0];
    let mut sum=vec![0];
    let mut left=vec![0];
    let mut right=vec![0];
    for t in 0..data.len() {
        let pos=data[t];
        let delta=1;
        let mut old=roots[t];
        let mut lo=0;
        let mut hi=limit;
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
    let mut a=roots[l];
    let mut b=roots[r];
    let mut lo=0;
    let mut hi=limit;
    let mut counts=vec![];
    while hi-lo>1 {
        let mid=(lo+hi)/2;
        let count=sum[left[b]]-sum[left[a]];
        counts.push(count);
        if k<=count { hi=mid; a=left[a]; b=left[b]; }
        else { lo=mid; k-=count; a=right[a]; b=right[b]; }
    }
    println!("順位の値 {}",lo);
}
