fn main() {
    let keys = [8, 1, 3, 7, 2, 4, 9, 6];
    let n = keys.len();
    let mut parent = vec![];
    let mut degree = vec![];
    let mut result = vec![];
    let mut minimum = 0;
    for i in 0..n {
        parent.push(-1);
        degree.push(0);
        if keys[i] < keys[minimum] {
            minimum = i;
        }
    }
    for t in 0..n {
        result.push(keys[minimum]);
        parent[minimum] = -2;
        for i in 0..n {
            if parent[i] == minimum {
                parent[i] = -1;
            }
        }
        let mut roots = vec![-1; n + 1];
        for i in 0..n {
            if parent[i] != -1 {
                continue;
            }
            let mut x = i;
            while roots[degree[x]] >= 0 {
                let mut y = roots[degree[x]];
                roots[degree[x]] = -1;
                if keys[y] < keys[x] {
                    let tmp = x;
                    x = y;
                    y = tmp;
                }
                parent[y] = x;
                degree[x] += 1;
            }
            roots[degree[x]] = x;
        }
        minimum = -1;
        for j in 0..n {
            if parent[j] == -1 && (minimum < 0 || keys[j] < keys[minimum]) {
                minimum = j;
            }
        }
    }
    println!("抽出 {:?}", result);
}
