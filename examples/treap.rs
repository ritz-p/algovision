fn main() {
    let key = [5,2,9,1,4,7,8];
    let priority = [20,35,29,17,42,30,24];
    let n = key.len();
    let mut left = vec![-1;n];
    let mut right = vec![-1;n];
    let mut parent = vec![-1;n];
    let mut root = 0;
    for i in 1..n {
        let mut p = root;
        while p >= 0 {
            parent[i] = p;
            if key[i] < key[p] { p = left[p]; }
            else { p = right[p]; }
        }
        p = parent[i];
        if key[i] < key[p] { left[p] = i; } else { right[p] = i; }
        // 優先度の高い子を回転で上げる
        while p >= 0 && priority[p] < priority[i] {
            let g = parent[p];
            if left[p] == i {
                left[p] = right[i];
                if left[p] >= 0 { parent[left[p]] = p; }
                right[i] = p;
            } else {
                right[p] = left[i];
                if right[p] >= 0 { parent[right[p]] = p; }
                left[i] = p;
            }
            parent[i] = g;
            parent[p] = i;
            if g < 0 { root = i; }
            else if left[g] == p { left[g] = i; }
            else { right[g] = i; }
            p = g;
        }
    }
    println!("根 {}　左 {:?}　右 {:?}", key[root], left, right);
}
