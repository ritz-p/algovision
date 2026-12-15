fn main() {
    let input = [8,3,12,1,7,10,15,4,5,6,2,14];
    let n = input.len()+1;
    let mut keys = vec![vec![0;3];n];
    let mut child = vec![vec![-1;4];n];
    let mut count = vec![0;n];
    let mut root = 0;
    let mut used = 1;
    for x in input.iter().copied() {
        if count[root] == 3 {
            child[used][0] = root;
            root = used;
            used += 1;
        }
        let mut u = root;
        while child[u][0] >= 0 {
            let mut i = 0;
            while i < count[u] && x > keys[u][i] { i += 1; }
            let v = child[u][i];
            if count[v] == 3 {
                // 満杯の子を分割し、中央のキーを親に移す
                let r = used;
                used += 1;
                keys[r][0] = keys[v][2];
                count[r] = 1;
                count[v] = 1;
                child[r][0] = child[v][2];
                child[r][1] = child[v][3];
                let mut j = count[u];
                while j > i {
                    keys[u][j] = keys[u][j-1];
                    child[u][j+1] = child[u][j];
                    j -= 1;
                }
                child[u][i+1] = r;
                keys[u][i] = keys[v][1];
                count[u] += 1;
                if x > keys[u][i] { i += 1; }
            }
            u = child[u][i];
        }
        let mut pos = count[u];
        while pos > 0 && x < keys[u][pos-1] {
            keys[u][pos] = keys[u][pos-1];
            pos -= 1;
        }
        keys[u][pos] = x;
        count[u] += 1;
    }
    println!("根の番号 {}　キー数 {:?}", root, count);
}
