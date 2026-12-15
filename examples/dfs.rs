// @viz graph edges current=u seen=seen frontier=stack
fn main() {
    let edges = [
        [0,1,1,0,0,0],
        [0,0,0,1,1,0],
        [0,0,0,0,0,1],
        [0,0,0,0,0,1],
        [0,0,0,0,0,0],
        [0,0,0,0,1,0],
    ];
    let mut stack = vec![0];
    let mut seen = vec![0; edges.len()];
    let mut order = vec![];
    while stack.len() > 0 {
        let u = stack[stack.len() - 1];
        stack.pop();
        if seen[u] == 0 {
            order.push(u);
            seen[u] = 1;
            for v in 0..edges.len() {
                if edges[u][v] != 0 && seen[v] == 0 {
                    stack.push(v);
                }
            }
        }
    }
    println!("{:?}", order);
}
