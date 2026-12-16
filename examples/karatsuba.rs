fn mul(x: i32, y: i32) -> i32 {
    if x < 10 || y < 10 {
        return x * y;
    }
    let mut scale = 10;
    let mut t = x;
    if y > t {
        t = y;
    }
    while t >= 1000 {
        t /= 100;
        scale *= 10;
    }
    let a = x / scale;
    let b = x % scale;
    let c = y / scale;
    let d = y % scale;
    let p = mul(a, c);
    let q = mul(b, d);
    let z = mul(a + b, c + d) - p - q;
    p * scale * scale + z * scale + q
}
fn main() {
    let parts = [1234, 5678];
    let mut terms = vec![];
    let base = 100;
    let a = parts[0] / base;
    let b = parts[0] % base;
    let c = parts[1] / base;
    let d = parts[1] % base;
    terms.push(mul(a, c));
    terms.push(mul(b, d));
    terms.push(mul(a + b, c + d) - terms[0] - terms[1]);
    let product = terms[0] * base * base + terms[2] * base + terms[1];
    println!("積 {}", product);
}
