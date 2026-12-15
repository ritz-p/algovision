// @viz tree tree current=i path=path target=key found=hit
fn main() {
    let tree = [8, 4, 12, 2, 6, 10, 14, 1, 3, 5, 7];
    let key = 5;
    let mut i = 0;
    let mut path = vec![];
    let mut hit = tree.len();

    while i < tree.len() && hit == tree.len() {
        path.push(i);
        if tree[i] == key {
            hit = i;
        } else if tree[i] > key {
            i = 2 * i + 1;
        } else {
            i = 2 * i + 2;
        }
    }
    if hit < tree.len() {
        println!("位置 = {}", hit);
    } else {
        println!("見つかりません");
    }
}
