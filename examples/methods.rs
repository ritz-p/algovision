struct Counter { value: i32 }
impl Counter {
    fn add(&mut self, x: i32) { self.value += x; }
    fn twice(&self) -> i32 { self.value * 2 }
}
enum Mode { Keep, Double }
fn larger<T: Ord>(x: T, y: T) -> T {
    if x > y { x } else { y }
}
fn mark(s: &mut String) { s.push('!'); }
fn main() {
    let mut c = Counter { value: 3 };
    c.add(larger(4, 2));
    let mode = Mode::Double;
    let n = match mode { Mode::Keep => c.value, Mode::Double => c.twice() };
    let mut title = String::from("得点");
    mark(&mut title);
    println!("{} {}", title, n);
}
