fn main() {
    let mut arr = [6, 2, 7, 4, 3, 1];

    for i in 0..arr.len() {
        let mut min = i;
        for j in i + 1..arr.len() {
            if arr[j] < arr[min] {
                min = j;
            }
        }
        if min != i {
            arr.swap(i, min);
        }
    }

    println!("{:?}", arr);
}
