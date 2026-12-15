use std::collections::{HashMap, VecDeque};

struct Visit { id: i32, count: i32 }

fn mark(data: &mut [i32], pos: usize) {
    data[pos] += 1;
}

fn main() {
    let mut pending = VecDeque::new();
    let mut counts = HashMap::new();
    let mut last = Visit { id: 0, count: 0 };
    let mut visits = vec![0; 4];
    pending.push_back(2);
    pending.push_back(1);
    pending.push_front(1);
    pending.push_back(3);
    while let Some(id) = pending.pop_front() {
        mark(&mut visits, id);
        counts.insert(id, visits[id]);
        last.id = id;
        last.count = counts[&id];
    }
    println!("訪問数 = {:?}　最後の頂点 = {}", visits, last.id);
}
