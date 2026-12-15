fn fib(n: i32, cache: &mut [i32]) -> i32 {
    if cache[n] >= 0 { return cache[n]; }
    if n <= 1 { cache[n] = n; }
    else {
        let a = fib(n-1, cache);
        let b = fib(n-2, cache);
        cache[n] = a+b;
    }
    cache[n]
}

fn main() {
    let mut cache = vec![-1;8];
    let answer = fib(7, &mut cache);
    println!("答え = {}",answer);
}
