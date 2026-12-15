fn main() {
    let puzzle = [
        [0,0,0,0,7,8,9,1,2],
        [6,7,2,1,9,5,3,4,8],
        [1,9,8,3,4,2,0,6,7],
        [8,5,9,7,6,1,4,2,3],
        [4,2,0,8,5,3,7,9,1],
        [7,1,3,9,2,4,8,5,6],
        [9,6,1,0,3,7,2,8,4],
        [2,8,7,4,1,9,6,3,5],
        [0,4,5,2,8,6,0,7,9],
    ];
    let mut board = puzzle;
    let mut holes = vec![];
    let mut used = vec![vec![0;10];27];
    let mut valid = true;
    for i in 0..81 {
        let r = i/9;
        let c = i%9;
        let b = 18+r/3*3+c/3;
        let x = board[r][c];
        if x == 0 { holes.push(i); }
        else {
            if x < 1 || x > 9 || used[r][x]+used[9+c][x]+used[b][x] > 0 {
                valid = false;
            } else {
                used[r][x] = 1;
                used[9+c][x] = 1;
                used[b][x] = 1;
            }
        }
    }
    let mut k = 0;
    while valid && k >= 0 && k < holes.len() {
        let r = holes[k]/9;
        let c = holes[k]%9;
        let b = 18+r/3*3+c/3;
        let mut x = board[r][c];
        used[r][x] = 0;
        used[9+c][x] = 0;
        used[b][x] = 0;
        x += 1;
        while x <= 9 && used[r][x]+used[9+c][x]+used[b][x] > 0 { x += 1; }
        if x > 9 {
            board[r][c] = 0;
            k -= 1;
        } else {
            board[r][c] = x;
            used[r][x] = 1;
            used[9+c][x] = 1;
            used[b][x] = 1;
            k += 1;
        }
    }
    if valid && k == holes.len() { println!("解 {:?}",board); }
    else { println!("解なし"); }
}
