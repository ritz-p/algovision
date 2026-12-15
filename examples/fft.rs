fn main() {
    // 8 点、負の符号の離散フーリエ変換。実部と虚部は 10000 倍の固定小数点
    let signal = [1,2,3,4,0,0,0,0];
    let cos = [10000,7071,0,-7071];
    let sin = [0,-7071,-10000,-7071];
    let mut real = vec![0;8];
    let mut imag = vec![0;8];
    for i in 0..8 {
        let rev = i%2*4 + i/2%2*2 + i/4;
        real[rev] = signal[i]*10000;
    }
    let mut width = 2;
    while width <= 8 {
        let mut start = 0;
        while start < 8 {
            for j in 0..width/2 {
                let u = start+j;
                let v = u+width/2;
                let k = j*8/width;
                let re = (real[v]*cos[k]-imag[v]*sin[k])/10000;
                let im = (real[v]*sin[k]+imag[v]*cos[k])/10000;
                real[v] = real[u]-re;
                imag[v] = imag[u]-im;
                real[u] += re;
                imag[u] += im;
            }
            start += width;
        }
        width *= 2;
    }
    println!("実部 {:?}　虚部 {:?}（10000倍）",real,imag);
}
