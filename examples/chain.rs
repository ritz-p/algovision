fn main() {
    // -1 は末尾。配列内の位置とリストの順序は独立
    let values = [10, 30, 40, 20, 5];
    let mut next = [1, 2, -1, -1, -1];
    let mut head = 0;
    // 10 の直後に 20 を挿入
    let added = 3;
    next[added] = next[head];
    next[head] = added;
    // 先頭に 5 を追加、30 を削除
    let first = 4;
    next[first] = head;
    head = first;
    let removed = next[added];
    next[added] = next[removed];
    let mut current = head;
    let mut order = vec![];
    while current >= 0 {
        order.push(values[current]);
        current = next[current];
    }
    println!("順序 = {:?}", order);
}
