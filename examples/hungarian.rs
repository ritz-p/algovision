fn main() {
    let cost = [[4, 1, 3], [2, 0, 5], [3, 2, 2]];
    let n = cost.len();
    let mut u = vec![0; n + 1];
    let mut v = vec![0; n + 1];
    let mut matched = vec![0; n + 1];
    let mut way = vec![0; n + 1];
    for i in 1..=n {
        matched[0] = i;
        let mut j = 0;
        let mut slack = vec![1000000; n + 1];
        let mut used = vec![0; n + 1];
        loop {
            used[j] = 1;
            let r = matched[j];
            let mut delta = 1000000;
            let mut next = 0;
            for k in 1..=n {
                if used[k] == 0 {
                    let d = cost[r - 1][k - 1] - u[r] - v[k];
                    if d < slack[k] {
                        slack[k] = d;
                        way[k] = j;
                    }
                    if slack[k] < delta {
                        delta = slack[k];
                        next = k;
                    }
                }
            }
            for k in 0..=n {
                if used[k] > 0 {
                    u[matched[k]] += delta;
                    v[k] -= delta;
                } else {
                    slack[k] -= delta;
                }
            }
            j = next;
            if matched[j] == 0 {
                break;
            }
        }
        while j > 0 {
            let prev = way[j];
            matched[j] = matched[prev];
            j = prev;
        }
    }
    let mut result = vec![];
    for i in 1..=n {
        result.push(matched[i] - 1);
    }
    println!("最小費用 {} / {:?}", 0 - v[0], result);
}
