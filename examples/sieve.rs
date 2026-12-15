fn main() {
    let n = 49;
    let mut prime = vec![1;n+1];
    prime[0] = 0;
    prime[1] = 0;
    let mut p = 2;
    while p*p <= n {
        if prime[p] == 1 {
            let mut j = p*p;
            while j <= n {
                prime[j] = 0;
                j += p;
            }
        }
        p += 1;
    }
    let mut result = vec![];
    for i in 2..=n {
        if prime[i] == 1 { result.push(i); }
    }
    println!("素数 {:?}",result);
}
