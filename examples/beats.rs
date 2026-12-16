fn main() {
    // 要素数は 2 のべき乗。各操作は [左,右) の上限
    let data=[7,2,6,5,1,8,3,8];
    let ops=[[0,8,7],[1,6,4],[2,8,3]];
    let n=data.len();
    let mut peak=vec![-1;2*n];
    let mut next=vec![-1;2*n];
    let mut count=vec![0;2*n];
    let mut sum=vec![0;2*n];
    for i in 0..n {
        peak[n+i]=data[i]; count[n+i]=1; sum[n+i]=data[i];
    }
    for q in 0..=ops.len() {
        let mut stack=vec![1];
        let mut left=vec![0];
        let mut right=vec![n];
        while stack.len()>0 {
            let node=stack.remove(stack.len()-1);
            let l=left.remove(left.len()-1);
            let r=right.remove(right.len()-1);
            if node<0 {
                // 帰りがけに両子から最大・第2最大・個数・和を再計算
                let p=0-node;
                let mut a=p*2;
                let mut b=a+1;
                if peak[a]<peak[b] { a+=1; b-=1; }
                peak[p]=peak[a]; next[p]=next[a]; count[p]=count[a];
                sum[p]=sum[a]+sum[b];
                if peak[a]==peak[b] {
                    count[p]+=count[b];
                    if next[p]<next[b] { next[p]=next[b]; }
                } else if next[p]<peak[b] { next[p]=peak[b]; }
                continue;
            }
            if q==0 && node>=n { continue; }
            if q>0 {
                let cap=ops[q-1][2];
                if l>=ops[q-1][1] || r<=ops[q-1][0] || peak[node]<=cap { continue; }
                if ops[q-1][0]<=l && r<=ops[q-1][1] && next[node]<cap {
                    sum[node]-=(peak[node]-cap)*count[node];
                    peak[node]=cap;
                    continue;
                }
                for c in (node*2)..(node*2+2) {
                    if peak[c]>peak[node] {
                        sum[c]-=(peak[c]-peak[node])*count[c];
                        peak[c]=peak[node];
                    }
                }
            }
            let mid=(l+r)/2;
            stack.push(0-node); left.push(l); right.push(r);
            stack.push(node*2+1); left.push(mid); right.push(r);
            stack.push(node*2); left.push(l); right.push(mid);
        }
    }
    println!("区間和 {}",sum[1]);
}
