use std::collections::{BinaryHeap, HashSet};

fn main() {
    let input = [5,3,8,1,3,9,8,2];
    let mut heap = BinaryHeap::new();
    let mut seen = HashSet::new();
    let mut last = (0,0);
    for (i, x) in input.iter().copied().enumerate() {
        if seen.insert(x) {
            heap.push(x);
            last.0 = i;
            last.1 = x;
        }
    }
    let mut output = vec![];
    while let Some(x) = heap.pop() {
        output.push(x);
    }
    let (index, value) = last;
    println!("最後の追加 [{}] = {}　大きい順 {:?}", index, value, output);
}
