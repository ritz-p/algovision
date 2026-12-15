fn main() {
    // 0,1,2 の列から複数のパターンを検索。-1 は空欄
    let patterns = [[0,1,-1],[1,-1,-1],[1,0,1],[2,0,-1]];
    let text = [2,0,1,0,1,2,0,1];
    let mut next = vec![vec![0;3];1+patterns.len()*3];
    let mut fail = vec![0;next.len()];
    let mut output = vec![0;next.len()];
    let mut size = 1;
    for p in 0..patterns.len() {
        let mut u = 0;
        for j in 0..3 {
            let c = patterns[p][j];
            if c>=0 {
                if next[u][c]==0 {
                    next[u][c] = size;
                    size += 1;
                }
                u = next[u][c];
            }
        }
        output[u] = output[u] | (1 << p);
    }
    let mut q = vec![];
    for c in 0..3 { if next[0][c]!=0 { q.push(next[0][c]); } }
    while q.len()>0 {
        let u = q.remove(0);
        for c in 0..3 {
            let v = next[u][c];
            if v!=0 {
                let mut f = fail[u];
                while f!=0 && next[f][c]==0 { f = fail[f]; }
                fail[v] = next[f][c];
                output[v] = output[v] | output[fail[v]];
                q.push(v);
            }
        }
    }
    let mut state = 0;
    let mut hits = vec![];
    for i in 0..text.len() {
        let c = text[i];
        while state!=0 && next[state][c]==0 { state = fail[state]; }
        state = next[state][c];
        for p in 0..patterns.len() {
            if (output[state] & (1 << p))!=0 {
                hits.push(i);
                println!("末尾 {}　パターン {}",i,p);
            }
        }
    }
    println!("一致数 = {}",hits.len());
}
