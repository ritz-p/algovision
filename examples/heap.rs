fn main() {
    let data = [4, 9, 2, 7, 5, 1, 8, 3];
    let mut heap = vec![];

    // 挿入した値が親より大きい間、上へ移動
    for i in 0..data.len() {
        heap.push(data[i]);
        let mut pos = heap.len() - 1;
        while pos > 0 && heap[pos] > heap[(pos - 1) / 2] {
            let up = (pos - 1) / 2;
            heap.swap(pos, up);
            pos = up;
        }
    }
    println!("最大ヒープ = {:?}", heap);

    // 最大値を取り出し、根に移した要素を下へ移動
    let mut result = vec![];
    while heap.len() > 0 {
        let end = heap.len() - 1;
        heap.swap(0, end);
        result.push(heap[end]);
        heap.pop();
        let mut pos = 0;
        let mut done = false;
        while !done && 2 * pos + 1 < heap.len() {
            let mut child = 2 * pos + 1;
            if child + 1 < heap.len() && heap[child] < heap[child + 1] {
                child += 1;
            }
            if heap[pos] < heap[child] {
                heap.swap(pos, child);
                pos = child;
            } else {
                done = true;
            }
        }
    }
    println!("取り出し順 = {:?}", result);
}
