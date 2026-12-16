fn main() {
    let ranges = [
        [1, 3],
        [2, 6],
        [5, 8],
        [7, 11],
        [12, 15],
        [14, 20],
        [18, 19],
    ];
    let l = 6;
    let r = 9;
    let n = ranges.len();
    let mut peak = vec![-1; n * 4];
    let mut node = vec![-1; n * 4];
    let mut stack = vec![0, n, 1];
    while stack.len() > 0 {
        let p = stack.remove(stack.len() - 1);
        let b = stack.remove(stack.len() - 1);
        let a = stack.remove(stack.len() - 1);
        let m = (a + b) / 2;
        node[p] = m;
        for i in a..b {
            if ranges[i][1] > peak[p] {
                peak[p] = ranges[i][1];
            }
        }
        if a < m {
            stack.push(a);
            stack.push(m);
            stack.push(2 * p);
        }
        if m + 1 < b {
            stack.push(m + 1);
            stack.push(b);
            stack.push(2 * p + 1);
        }
    }
    let mut hit = vec![];
    let mut visited = vec![];
    stack.push(1);
    while stack.len() > 0 {
        let p = stack.remove(stack.len() - 1);
        let u = node[p];
        visited.push(u);
        if peak[p] < l {
            continue;
        }
        if ranges[u][0] <= r {
            if ranges[u][1] >= l {
                hit.push(u);
            }
            if node[2 * p + 1] >= 0 {
                stack.push(2 * p + 1);
            }
        }
        if node[2 * p] >= 0 {
            stack.push(2 * p);
        }
    }
    println!("重なる区間 {:?}", hit);
}
