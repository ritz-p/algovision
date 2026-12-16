fn main() {
    // Kosaraju 法。1 回目の DFS で帰りがけ順を記録
    let edges = [
        [0,1,0,0,0,0,0],
        [0,0,1,0,0,0,0],
        [1,0,0,1,0,0,0],
        [0,0,0,0,1,0,0],
        [0,0,0,1,0,1,0],
        [0,0,0,0,0,0,1],
        [0,0,0,0,0,1,0],
    ];
    let n = edges.len();
    let mut seen = vec![0; n];
    let mut cursor = vec![0; n];
    let mut stack = vec![];
    let mut order = vec![];
    let mut component = vec![0; n];
    let mut count = 0;
    for root in 0..n {
        if seen[root] == 0 {
            stack.push(root);
            seen[root] = 1;
            while stack.len() > 0 {
                let u = stack[stack.len()-1];
                if cursor[u] == n {
                    order.push(u);
                    stack.pop();
                } else {
                    let v = cursor[u];
                    cursor[u] += 1;
                    if edges[u][v] > 0 && seen[v] == 0 {
                        seen[v] = 1;
                        stack.push(v);
                    }
                }
            }
        }
    }
    // 逆順に取り出し、逆向きの辺だけをたどる
    while order.len() > 0 {
        let root = order.remove(order.len()-1);
        if component[root] == 0 {
            count += 1;
            component[root] = count;
            stack.push(root);
            while stack.len() > 0 {
                let u = stack.remove(stack.len()-1);
                for v in 0..n {
                    if edges[v][u] > 0 && component[v] == 0 {
                        component[v] = count;
                        stack.push(v);
                    }
                }
            }
        }
    }
    let mut dag=vec![vec![0;count];count];
    for u in 0..n {
        for v in 0..n {
            if edges[u][v]>0 && component[u]!=component[v] {
                dag[component[u]-1][component[v]-1]=1;
            }
        }
    }
    println!("縮約 {:?}",dag);
}
