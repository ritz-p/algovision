// @viz queue queue
fn main() {
    let mut queue = vec![];
    for i in 1..=5 {
        queue.push(i * 10);
    }

    // 先に入れた値を先に取り出す
    while queue.len() > 0 {
        let front = queue.remove(0);
        println!("{}", front);
    }
}
