fn main() {
    let mut data = [170,45,75,90,802,24,2,66,45];
    let mut max = 0;
    for x in data.iter().copied() {
        if x > max { max = x; }
    }
    let mut place = 1;
    let mut output = vec![0;data.len()];
    while max/place > 0 {
        let mut count = vec![0;10];
        for i in 0..data.len() { count[data[i]/place%10] += 1; }
        for d in 1..10 { count[d] += count[d-1]; }
        for j in 1..=data.len() {
            let x = data[data.len()-j];
            let d = x/place%10;
            count[d] -= 1;
            output[count[d]] = x;
        }
        for i in 0..data.len() { data[i] = output[i]; }
        place *= 10;
    }
    println!("{:?}",data);
}
