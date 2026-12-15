fn main() {
    let input = [252,105];
    let mut a = input[0];
    let mut b = input[1];
    let mut remainders = vec![a,b];
    while b != 0 {
        let r = a%b;
        remainders.push(r);
        a = b;
        b = r;
    }
    println!("最大公約数 {}",a);
}
