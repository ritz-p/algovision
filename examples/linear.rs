// @viz cells data current=i target=key found=hit
fn main() {
    let data = [9, 4, 2, 8, 3, 7, 1];
    let key = 3;
    let mut hit = data.len();
    let mut i = 0;
    while i < data.len() && hit == data.len() {
        if data[i] == key {
            hit = i;
        } else {
            i += 1;
        }
    }
    if hit < data.len() {
        println!("位置 = {}", hit);
    } else {
        println!("見つかりません");
    }
}
