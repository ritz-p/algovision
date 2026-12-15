fn merge_sort(a: Vec<i32>) -> Vec<i32> {
    if a.len() <= 1 {
        return a;
    }
    let middle = a.len() / 2;
    let mut low = vec![];
    let mut high = vec![];
    for i in 0..middle {
        low.push(a[i]);
    }
    for i in middle..a.len() {
        high.push(a[i]);
    }

    let left = merge_sort(low);
    let right = merge_sort(high);
    let mut result = vec![];
    let mut i = 0;
    let mut j = 0;
    while i < left.len() || j < right.len() {
        if j == right.len() || (i < left.len() && left[i] <= right[j]) {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }
    result
}

fn main() {
    let data = vec![4, 2, 6, 1, 3, 7, 5];
    let sorted = merge_sort(data);
    println!("{:?}", sorted);
}
