fn main() {
    let mut data = [9,5,1,8,4,2,7,6,3,5];
    let mut gap = data.len()/2;
    while gap > 0 {
        for i in gap..data.len() {
            let mut j = i;
            while j >= gap && data[j-gap] > data[j] {
                data.swap(j-gap,j);
                j -= gap;
            }
        }
        gap /= 2;
    }
    println!("{:?}",data);
}
