fn quick(a: Vec<i32>) -> Vec<i32> {
    if a.len() <= 1 {
        return a;
    }
    let pivot = a[0];
    let mut low = vec![];
    let mut high = vec![];
    for i in 1..a.len() {
        if a[i] < pivot {
            low.push(a[i]);
        } else {
            high.push(a[i]);
        }
    }

    let mut result = quick(low);
    result.push(pivot);
    let right = quick(high);
    for i in 0..right.len() {
        result.push(right[i]);
    }
    result
}

fn main() {
    let data = vec![4, 2, 6, 1, 3, 7, 5];
    let sorted = quick(data);
    println!("{:?}", sorted);
}
