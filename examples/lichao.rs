fn main() {
    // 各行が傾きと切片。整数 x の範囲は [0,n)
    let lines=[[2,1],[-2,14],[0,5],[-1,10]];
    let n=8;
    let mut tree=vec![-1;4*n];
    for i in 0..lines.len() {
        let mut id=i;
        let mut p=1;
        let mut l=0;
        let mut r=n;
        while l<r {
            let old=tree[p];
            if old<0 { tree[p]=id; break; }
            let mid=(l+r)/2;
            let left=lines[id][0]*l+lines[id][1]<lines[old][0]*l+lines[old][1];
            let center=lines[id][0]*mid+lines[id][1]<lines[old][0]*mid+lines[old][1];
            if center { tree[p]=id; id=old; }
            if left!=center { p=p*2; r=mid; }
            else { p=p*2+1; l=mid+1; }
        }
    }
    let mut best=vec![];
    for x in 0..n {
        let mut p=1;
        let mut l=0;
        let mut r=n;
        let mut low=999999;
        while l<r && tree[p]>=0 {
            let id=tree[p];
            let y=lines[id][0]*x+lines[id][1];
            if y<low { low=y; }
            let mid=(l+r)/2;
            if x==mid { break; }
            if x<mid { p=p*2; r=mid; }
            else { p=p*2+1; l=mid+1; }
        }
        best.push(low);
    }
    println!("最小値 {:?}",best);
}
