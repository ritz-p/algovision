fn main() {
    let text=[0,1,2,1,0,1,2,0,1];
    let pat=[0,1,2];
    let m=pat.len();
    let modulus=13;
    let mut factor=1;
    let mut wanted=0;
    let mut hash=0;
    for i in 0..m {
        if i>0 { factor=factor*4%modulus; }
        wanted=(wanted*4+pat[i])%modulus;
        hash=(hash*4+text[i])%modulus;
    }
    let mut hits=Vec::new();
    let mut windows=Vec::new();
    for start in 0..text.len()-m+1 {
        windows.push(hash);
        if hash==wanted {
            let mut equal=true;
            for j in 0..m {
                if text[start+j]!=pat[j] { equal=false; break; }
            }
            if equal { hits.push(start); }
        }
        if start+m<text.len() {
            hash=((hash-text[start]*factor)*4+text[start+m])%modulus;
            if hash<0 { hash+=modulus; }
        }
    }
    println!("一致 {:?}",hits);
}
