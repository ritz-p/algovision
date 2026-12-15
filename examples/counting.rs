fn main() {
    let mut data = [4,2,2,8,3,3,1,0,6];
    let mut max = 0;
    for x in data.iter().copied() {
        if x > max { max = x; }
    }
    let mut count = vec![0;max+1];
    for i in 0..data.len() { count[data[i]] += 1; }
    let mut pos = 0;
    for x in 0..count.len() {
        while count[x] > 0 {
            data[pos] = x;
            pos += 1;
            count[x] -= 1;
        }
    }
    println!("{:?}",data);
}
