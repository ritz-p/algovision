fn aux(x:i32,p:&[i32],l:&[i32],r:&[i32])->bool {
    return p[x]<0 || (l[p[x]]!=x && r[p[x]]!=x);
}
fn rotate(x:i32,p:&mut [i32],l:&mut [i32],r:&mut [i32]) {
    let y=p[x];
    let z=p[y];
    if !aux(y,p,l,r) {
        if l[z]==y { l[z]=x; } else { r[z]=x; }
    }
    if l[y]==x {
        l[y]=r[x];
        if r[x]>=0 { p[r[x]]=y; }
        r[x]=y;
    } else {
        r[y]=l[x];
        if l[x]>=0 { p[l[x]]=y; }
        l[x]=y;
    }
    p[y]=x;
    p[x]=z;
}
fn splay(x:i32,p:&mut [i32],l:&mut [i32],r:&mut [i32]) {
    while !aux(x,p,l,r) {
        let y=p[x];
        if !aux(y,p,l,r) {
            if (l[y]==x)==(l[p[y]]==y) { rotate(y,p,l,r); }
            else { rotate(x,p,l,r); }
        }
        rotate(x,p,l,r);
    }
}
fn access(x:i32,p:&mut [i32],l:&mut [i32],r:&mut [i32]) {
    let mut v=x;
    let mut last=-1;
    while v>=0 {
        splay(v,p,l,r);
        r[v]=last;
        last=v;
        v=p[v];
    }
    splay(x,p,l,r);
}
fn main() {
    // 1 は根を連結、0 は親から切断、2 は根を検索
    let ops=[[1,1,0],[1,2,1],[1,3,1],[1,4,2],[2,4,0],[0,2,0],[2,4,0],[1,2,3],[2,4,0]];
    let n=5;
    let mut parent=vec![-1;n];
    let mut left=vec![-1;n];
    let mut right=vec![-1;n];
    let mut forest=vec![-1;n];
    let mut roots=vec![];
    for i in 0..ops.len() {
        let kind=ops[i][0];
        let x=ops[i][1];
        let y=ops[i][2];
        access(x,&mut parent,&mut left,&mut right);
        if kind==1 && left[x]<0 {
            access(y,&mut parent,&mut left,&mut right);
            let mut top=y;
            while left[top]>=0 { top=left[top]; }
            if top!=x { parent[x]=y; forest[x]=y; }
        } else if kind==0 && left[x]>=0 {
            parent[left[x]]=-1;
            left[x]=-1;
            forest[x]=-1;
        } else if kind==2 {
            let mut top=x;
            while left[top]>=0 { top=left[top]; }
            roots.push(top);
            splay(top,&mut parent,&mut left,&mut right);
        }
    }
    println!("根 {:?}",roots);
}
