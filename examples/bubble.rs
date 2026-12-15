fn main() {
    let mut arr = vec![5, 3, 8, 1, 2];

    for i in 0..arr.len() {
        for j in 0..arr.len() - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }

    println!("{:?}", arr);
}
