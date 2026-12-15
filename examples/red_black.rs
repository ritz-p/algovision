fn main() {
    // 左傾赤黒木。n 番は黒の空ノード
    let data = [20, 10, 30, 25, 28, 5, 1, 40, 50];
    let n = data.len();
    let mut key = vec![0; n];
    let mut left = vec![n; n];
    let mut right = vec![n; n];
    let mut red = vec![0; n+1];
    let mut root = n;
    for i in 0..n {
        let target = data[i];
        let mut path = vec![];
        let mut cur = root;
        while cur != n && key[cur] != target {
            path.push(cur);
            if key[cur] > target { cur = left[cur]; }
            else { cur = right[cur]; }
        }
        if cur == n {
            key[i] = target;
            red[i] = 1;
            let mut branch = i;
            while path.len() > 0 {
                let mut h = path[path.len()-1];
                path.pop();
                if target < key[h] { left[h] = branch; }
                else { right[h] = branch; }

                // 右に傾く赤リンクを左回転
                if red[right[h]] == 1 && red[left[h]] == 0 {
                    let x = right[h];
                    right[h] = left[x];
                    left[x] = h;
                    red[x] = red[h];
                    red[h] = 1;
                    h = x;
                }
                // 赤が左に連続したら右回転
                if red[left[h]] == 1 && red[left[left[h]]] == 1 {
                    let x = left[h];
                    left[h] = right[x];
                    right[x] = h;
                    red[x] = red[h];
                    red[h] = 1;
                    h = x;
                }
                if red[left[h]] == 1 && red[right[h]] == 1 {
                    red[h] = 1 - red[h];
                    red[left[h]] = 0;
                    red[right[h]] = 0;
                }
                branch = h;
                if path.len() == 0 { root = branch; }
                else {
                    let p = path[path.len()-1];
                    if target < key[p] { left[p] = branch; }
                    else { right[p] = branch; }
                }
            }
            root = branch;
            red[root] = 0;
            println!("挿入 = {}", target);
        }
    }
    println!("根 = {}", key[root]);
}
