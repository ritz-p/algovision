// @viz cells data range=lo,hi current=mid target=key found=hit
fn main() {
    let data = [2, 5, 8, 12, 15, 19, 24, 30, 42];
    let key = 24;
    let mut lo = 0;
    let mut hi = data.len();
    let mut hit = data.len();

    while lo < hi && hit == data.len() {
        let mid = lo + (hi - lo) / 2;
        if data[mid] == key {
            hit = mid;
        } else if data[mid] < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if hit < data.len() {
        println!("位置 = {}", hit);
    } else {
        println!("見つかりません");
    }
}
