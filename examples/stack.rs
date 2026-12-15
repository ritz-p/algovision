// @viz stack stack
fn main() {
    let mut stack = vec![];
    for i in 1..=5 {
        stack.push(i * 10);
    }

    // 後から積んだ値を先に取り出す
    while stack.len() > 0 {
        let top = stack[stack.len() - 1];
        stack.pop();
        println!("{}", top);
    }
}
