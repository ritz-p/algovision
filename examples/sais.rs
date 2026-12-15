fn induce(t: Vec<i32>, kind: Vec<i32>, order: Vec<i32>) -> Vec<i32> {
    let n=t.len();
    let mut sa=vec![-1;n];
    let mut begin=vec![0;n+1];
    for i in 0..n { begin[t[i]+1]+=1; }
    for i in 1..=n { begin[i]+=begin[i-1]; }
    let mut end=vec![0;n];
    for i in 0..n { end[i]=begin[i+1]; }
    let mut k=order.len();
    while k>0 {
        k-=1;
        let j=order[k];
        end[t[j]]-=1;
        sa[end[t[j]]]=j;
    }
    // L 型を左から、S 型を右から誘導
    for i in 0..n {
        let j=sa[i]-1;
        if j>=0 && kind[j]==0 {
            sa[begin[t[j]]]=j;
            begin[t[j]]+=1;
        }
    }
    for i in 0..n { end[i]=0; }
    for i in 0..n { end[t[i]]+=1; }
    for i in 1..n { end[i]+=end[i-1]; }
    k=n;
    while k>0 {
        k-=1;
        let j=sa[k]-1;
        if j>=0 && kind[j]==1 {
            end[t[j]]-=1;
            sa[end[t[j]]]=j;
        }
    }
    sa
}

fn sais(t: Vec<i32>) -> Vec<i32> {
    let n=t.len();
    let mut kind=vec![0;n];
    kind[n-1]=1;
    let mut k=n-1;
    while k>0 {
        k-=1;
        if t[k]<t[k+1] || (t[k]==t[k+1] && kind[k+1]==1) { kind[k]=1; }
    }
    let mut lms=vec![];
    let mut rank=vec![-1;n];
    for i in 1..n {
        if kind[i]==1 && kind[i-1]==0 { rank[i]=lms.len(); lms.push(i); }
    }
    let first=induce(t,kind,lms);
    let mut names=vec![0;lms.len()];
    let mut prev=-1;
    let mut label=0;
    for i in 0..n {
        let a=first[i];
        if rank[a]<0 { continue; }
        if prev>=0 {
            let mut j=0;
            loop {
                if t[a+j]!=t[prev+j] || kind[a+j]!=kind[prev+j] { label+=1; break; }
                if j>0 && (rank[a+j]>=0 || rank[prev+j]>=0) { break; }
                j+=1;
            }
        }
        names[rank[a]]=label;
        prev=a;
    }
    let mut sorted=vec![0;lms.len()];
    if label+1<lms.len() {
        let reduced=sais(names);
        for i in 0..lms.len() { sorted[i]=lms[reduced[i]]; }
    } else {
        for i in 0..lms.len() { sorted[names[i]]=lms[i]; }
    }
    induce(t,kind,sorted)
}

fn main() {
    // 記号は 1..長さ、末尾だけ 0
    let text=vec![2,1,3,1,3,1,3,1,0];
    let sa=sais(text);
    println!("接尾辞配列 {:?}",sa);
}
