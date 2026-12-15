fn rotate(x:i32,left:&mut [i32],right:&mut [i32],parent:&mut [i32]) {
    let p=parent[x];
    let g=parent[p];
    if left[p]==x {
        left[p]=right[x];
        if left[p]>=0 { parent[left[p]]=p; }
        right[x]=p;
    } else {
        right[p]=left[x];
        if right[p]>=0 { parent[right[p]]=p; }
        left[x]=p;
    }
    parent[p]=x;
    parent[x]=g;
    if g>=0 {
        if left[g]==p { left[g]=x; }
        else { right[g]=x; }
    }
}
fn main() {
    let key=[8,4,10,2,6,5,7];
    let target=5;
    let n=key.len();
    let mut parent=vec![-1;n];
    let mut left=vec![-1;n];
    let mut right=vec![-1;n];
    let mut root=0;
    for i in 1..n {
        let mut v=0;
        while v>=0 {
            parent[i]=v;
            if key[i]<key[v] { v=left[v]; }
            else { v=right[v]; }
        }
        if key[i]<key[parent[i]] { left[parent[i]]=i; }
        else { right[parent[i]]=i; }
    }
    let mut x=root;
    while key[x]!=target {
        let mut child=left[x];
        if target>key[x] { child=right[x]; }
        if child<0 { break; }
        x=child;
    }
    while parent[x]>=0 {
        let p=parent[x];
        let g=parent[p];
        if g>=0 {
            if (left[g]==p)==(left[p]==x) { rotate(p,&mut left,&mut right,&mut parent); }
            else { rotate(x,&mut left,&mut right,&mut parent); }
        }
        rotate(x,&mut left,&mut right,&mut parent);
    }
    root=x;
    println!("根 {}",key[root]);
}
