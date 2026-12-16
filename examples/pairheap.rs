fn main() {
    let keys = [6, 2, 4, 9, 1, 7, 3];
    let n = keys.len();
    let mut parent = vec![-2; n];
    let mut first = vec![-1; n];
    let mut next = vec![-1; n];
    let mut result = vec![];
    let mut root = -1;
    for i in 0..n {
        let mut a = root;
        let mut b = i;
        if a < 0 || keys[b] < keys[a] {
            a = i;
            b = root;
        }
        if b >= 0 {
            parent[b] = a;
            next[b] = first[a];
            first[a] = b;
        }
        root = a;
        parent[root] = -1;
    }
    while root >= 0 {
        result.push(keys[root]);
        parent[root] = -2;
        let mut child = first[root];
        let mut pairs = vec![];
        while child >= 0 {
            let mut a = child;
            let mut b = next[a];
            child = -1;
            if b >= 0 {
                child = next[b];
                if keys[b] < keys[a] {
                    let tmp = a;
                    a = b;
                    b = tmp;
                }
                parent[b] = a;
                next[b] = first[a];
                first[a] = b;
            }
            parent[a] = -1;
            next[a] = -1;
            pairs.push(a);
        }
        root = -1;
        while pairs.len() > 0 {
            let mut v = pairs.remove(pairs.len() - 1);
            if root < 0 {
                root = v;
            } else {
                if keys[v] < keys[root] {
                    let tmp = root;
                    root = v;
                    v = tmp;
                }
                parent[v] = root;
                next[v] = first[root];
                first[root] = v;
            }
        }
    }
    println!("抽出 {:?}", result);
}
