fn main() {
    // 整列済みキーから葉を一括構築
    let data=[1,3,4,6,8,9,11,13,15,20];
    let lo=4;
    let hi=13;
    let n=data.len();
    let count=(n+2)/3;
    let mut leaves=vec![vec![0;3];count];
    let mut used=vec![0;count];
    let mut next=vec![-1;count];
    let mut keys=Vec::new();
    for i in 0..n {
        let leaf=i*count/n;
        if leaf>0 && used[leaf]==0 {
            keys.push(data[i]);
            next[leaf-1]=leaf;
        }
        leaves[leaf][used[leaf]]=data[i];
        used[leaf]+=1;
    }
    let mut node=0;
    while node<keys.len() && keys[node]<=lo { node+=1; }
    let mut found=Vec::new();
    while node>=0 {
        for j in 0..used[node] {
            let k=leaves[node][j];
            if k>=lo && k<=hi { found.push(k); }
        }
        if leaves[node][used[node]-1]>=hi { break; }
        node=next[node];
    }
    println!("範囲 {:?}",found);
}
