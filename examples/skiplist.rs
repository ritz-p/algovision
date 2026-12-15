fn main() {
    // 0 は先頭。各ノードの高さを固定して再現する
    let key=[0,6,2,9,4,8,1];
    let height=[3,2,1,3,2,1,1];
    let target=8;
    let n=key.len();
    let mut next=vec![vec![0;n];3];
    for i in 1..n {
        let mut p=0;
        let mut k=3;
        while k>0 {
            k-=1;
            while next[k][p]!=0 && key[next[k][p]]<key[i] { p=next[k][p]; }
            if k<height[i] {
                next[k][i]=next[k][p];
                next[k][p]=i;
            }
        }
    }
    let mut path=Vec::new();
    let mut p=0;
    let mut k=3;
    while k>0 {
        k-=1;
        while next[k][p]!=0 && key[next[k][p]]<=target {
            p=next[k][p];
            path.push(key[p]);
        }
    }
    println!("探索 {:?} 発見 {}",path,p!=0 && key[p]==target);
}
