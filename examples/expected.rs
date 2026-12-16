fn main() {
    // コインの表で 1、裏で 2 進む。残り距離ごとに期待手数を計算
    let distance=7;
    let mut num=vec![0];
    let mut den=vec![1];
    for i in 1..=distance {
        den.push(den[i-1]*2);
        let mut value=den[i]+num[i-1];
        if i>1 { value+=2*num[i-2]; }
        num.push(value);
    }
    println!("期待手数 {}/{}",num[distance],den[distance]);
}
