fn main() {
    let mut arr = vec![3, -2, 6, 0, 3, 1];

    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }

    println!("{:?}", arr);
}
