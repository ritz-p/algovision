fn main() {
    // 底、指数、法
    let input = [3,13,1000];
    let mut base = input[0]%input[2];
    let mut exp = input[1];
    let mut result = 1%input[2];
    let mut powers = vec![];
    let mut bits = vec![];
    while exp > 0 {
        powers.push(base);
        bits.push(exp%2);
        if exp%2 == 1 { result = result*base%input[2]; }
        exp /= 2;
        base = base*base%input[2];
    }
    println!("べき剰余 {}",result);
}
