fn main() {
    let values = [7,6,5,3];
    let goal = 11;
    let n = values.len();
    let mut choice = vec![-1;n];
    let mut sum = 0;
    let mut i = 0;
    while i >= 0 && sum != goal {
        if i == n {
            i -= 1;
        } else if choice[i] == -1 {
            choice[i] = 1;
            sum += values[i];
            if sum <= goal { i += 1; }
        } else if choice[i] == 1 {
            choice[i] = 0;
            sum -= values[i];
            i += 1;
        } else {
            choice[i] = -1;
            i -= 1;
        }
    }
    if sum == goal { println!("選択 {:?}　和 {}",choice,sum); }
    else { println!("解なし"); }
}
