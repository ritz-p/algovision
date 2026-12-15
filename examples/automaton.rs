fn main() {
    // a=0, b=1, c=2。状態 0 は初期状態
    let text=[0,1,1,2,1];
    let cap=2*text.len()+1;
    let mut go=vec![vec![-1;3];cap];
    let mut link=vec![-1;cap];
    let mut len=vec![0;cap];
    let mut size=1;
    let mut last=0;
    for i in 0..text.len() {
        let c=text[i];
        let cur=size;
        size+=1;
        len[cur]=len[last]+1;
        let mut p=last;
        while p>=0 && go[p][c]<0 { go[p][c]=cur; p=link[p]; }
        if p<0 { link[cur]=0; }
        else {
            let q=go[p][c];
            if len[p]+1==len[q] { link[cur]=q; }
            else {
                let clone=size;
                size+=1;
                len[clone]=len[p]+1;
                link[clone]=link[q];
                for k in 0..3 { go[clone][k]=go[q][k]; }
                while p>=0 && go[p][c]==q { go[p][c]=clone; p=link[p]; }
                link[q]=clone;
                link[cur]=clone;
            }
        }
        last=cur;
    }
    let mut distinct=0;
    for i in 1..size { distinct+=len[i]-len[link[i]]; }
    println!("状態数 {} 部分文字列 {}",size,distinct);
}
