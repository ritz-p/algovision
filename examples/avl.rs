fn main() {
    // [1, 値] で挿入、[0, 値] で削除
    let ops = [[1,30],[1,20],[1,10],[1,25],[1,28],[1,40],[1,50],[1,5],[0,20],[0,30]];
    let avl = true;
    let nil = ops.len();
    let mut root = nil;
    let mut keys = vec![];
    let mut left = vec![nil; nil];
    let mut right = vec![nil; nil];
    let mut height = vec![0; nil + 1];

    for i in 0..ops.len() {
        let key = ops[i][1];
        let mut path = vec![];
        let mut cur = root;
        while cur != nil && keys[cur] != key {
            path.push(cur);
            if keys[cur] > key {
                cur = left[cur];
            } else {
                cur = right[cur];
            }
        }

        if ops[i][0] == 1 && cur == nil {
            let id = keys.len();
            keys.push(key);
            height[id] = 1;
            if path.len() == 0 {
                root = id;
            } else {
                let p = path[path.len() - 1];
                if key < keys[p] { left[p] = id; }
                else { right[p] = id; }
            }
        } else if ops[i][0] == 0 && cur != nil {
            // 子が二つあるときは右部分木の最小値を移す
            if left[cur] != nil && right[cur] != nil {
                let target = cur;
                path.push(cur);
                cur = right[cur];
                while left[cur] != nil {
                    path.push(cur);
                    cur = left[cur];
                }
                keys[target] = keys[cur];
            }
            let mut child = left[cur];
            if child == nil { child = right[cur]; }
            if path.len() == 0 {
                root = child;
            } else {
                let p = path[path.len() - 1];
                if left[p] == cur { left[p] = child; }
                else { right[p] = child; }
            }
            height[cur] = 0;
        }

        // 葉側から高さを更新し、AVL モードでは左右差を解消
        while avl && path.len() > 0 {
            let end = path.len() - 1;
            let z = path.remove(end);
            let l = left[z];
            let r = right[z];
            let balance = height[l] - height[r];
            height[z] = height[l] + 1;
            if balance < 0 { height[z] = height[r] + 1; }
            if balance > 1 || balance < -1 {
                let mut heavy = l;
                if balance < 0 { heavy = r; }
                let inner = height[left[heavy]] - height[right[heavy]];
                let double = balance * inner < 0;
                for phase in 0..2 {
                    if phase == 1 || double {
                        let mut x = z;
                        let mut turn_left = balance < 0;
                        if phase == 0 {
                            x = heavy;
                            turn_left = !turn_left;
                        }
                        let mut y = left[x];
                        if turn_left {
                            y = right[x];
                            right[x] = left[y];
                            left[y] = x;
                        } else {
                            left[x] = right[y];
                            right[y] = x;
                        }
                        if phase == 0 {
                            if balance > 0 { left[z] = y; }
                            else { right[z] = y; }
                        } else if path.len() == 0 {
                            root = y;
                        } else {
                            let p = path[path.len() - 1];
                            if left[p] == x { left[p] = y; }
                            else { right[p] = y; }
                        }
                        if turn_left { println!("左回転 {} → {}", keys[x], keys[y]); }
                        else { println!("右回転 {} → {}", keys[x], keys[y]); }
                        let changed = [x, y];
                        for t in 0..2 {
                            let idx = changed[t];
                            let lh = height[left[idx]];
                            let rh = height[right[idx]];
                            height[idx] = lh + 1;
                            if rh > lh { height[idx] = rh + 1; }
                        }
                    }
                }
            }
        }
    }
    // 中間順で木の内容を確認
    let mut stack = vec![];
    let mut sorted = vec![];
    let mut cur = root;
    while cur != nil || stack.len() > 0 {
        while cur != nil {
            stack.push(cur);
            cur = left[cur];
        }
        let last = stack.len() - 1;
        cur = stack.remove(last);
        sorted.push(keys[cur]);
        cur = right[cur];
    }
    println!("中間順 = {:?}", sorted);
}
