fn main() {
    // 2*i は変数 i、2*i+1 はその否定。各行のどちらかが真
    let clauses=[[0,2],[1,4],[3,5],[0,5]];
    let vars=3;
    let mut edges=vec![vec![0;2*vars];2*vars];
    for i in 0..clauses.len() {
        let a=clauses[i][0];
        let b=clauses[i][1];
        edges[a^1][b]=1;
        edges[b^1][a]=1;
    }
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
    let mut answer=vec![0;vars];
    let mut ok=true;
    for i in 0..vars {
        if component[2*i]==component[2*i+1] { ok=false; }
        if component[2*i]>component[2*i+1] { answer[i]=1; }
    }
    if ok { println!("充足 {:?}",answer); }
    else { println!("充足不能"); }
}
