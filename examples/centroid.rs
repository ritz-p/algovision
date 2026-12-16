fn main() {
    let edges = [
        [0, 1, 0, 0, 0, 0, 0],
        [1, 0, 1, 0, 0, 0, 0],
        [0, 1, 0, 1, 0, 0, 0],
        [0, 0, 1, 0, 1, 0, 0],
        [0, 0, 0, 1, 0, 1, 0],
        [0, 0, 0, 0, 1, 0, 1],
        [0, 0, 0, 0, 0, 1, 0],
    ];
    let n = edges.len();
    let mut parent = vec![-2; n];
    let mut order = vec![];
    let mut tasks = vec![0, -1];
    while tasks.len() > 0 {
        let p = tasks.remove(tasks.len() - 1);
        let root = tasks.remove(tasks.len() - 1);
        let mut prev = vec![-1; n];
        let mut q = vec![root];
        let mut i = 0;
        while i < q.len() {
            let u = q[i];
            i += 1;
            for v in 0..n {
                if edges[u][v] > 0 && parent[v] == -2 && prev[u] != v {
                    prev[v] = u;
                    q.push(v);
                }
            }
        }
        let mut size = vec![1; n];
        let mut largest = vec![0; n];
        while i > 0 {
            i -= 1;
            let v = q[i];
            let a = prev[v];
            if a >= 0 {
                size[a] += size[v];
                if size[v] > largest[a] {
                    largest[a] = size[v];
                }
            }
        }
        for j in 0..q.len() {
            let u = q[j];
            if 2 * largest[u] <= q.len() && 2 * size[u] >= q.len() {
                parent[u] = p;
                order.push(u);
                for v in 0..n {
                    if edges[u][v] > 0 && parent[v] == -2 {
                        tasks.push(v);
                        tasks.push(u);
                    }
                }
                break;
            }
        }
    }
    println!("重心の親 {:?}", parent);
}
