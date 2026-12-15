fn main() {
    // 記号 0, 1, 2 と、語の終わりを示す -1
    let words = [[0, 1, -1], [0, 1, 2], [0, 2, -1], [1, 0, 1]];
    let mut child = vec![vec![-1; 3]; 13];
    let mut terminal = vec![0; child.len()];
    let mut count = 1;
    let mut node = 0;
    for i in 0..words.len() {
        node = 0;
        for j in 0..words[i].len() {
            let letter = words[i][j];
            if letter >= 0 {
                if child[node][letter] == -1 {
                    child[node][letter] = count;
                    count += 1;
                }
                node = child[node][letter];
            }
        }
        terminal[node] = 1;
    }
    let query = [0, 1];
    node = 0;
    for i in 0..query.len() {
        let symbol = query[i];
        if node >= 0 { node = child[node][symbol]; }
    }
    println!("単語が存在 = {}", node >= 0 && terminal[node] == 1);
}
