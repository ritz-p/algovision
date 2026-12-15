fn main() {
    let n = 6;
    let mut pos = vec![-1;n];
    let mut row = 0;
    while row >= 0 && row < n {
        let mut col = pos[row]+1;
        pos[row] = -1;
        while col < n && pos[row] < 0 {
            let mut ok = true;
            for r in 0..row {
                let diff = pos[r]-col;
                if diff == 0 || diff == row-r || diff == r-row { ok = false; }
            }
            if ok { pos[row] = col; }
            col += 1;
        }
        if pos[row] < 0 { row -= 1; }
        else { row += 1; }
    }
    if row == n { println!("各行の列 {:?}",pos); }
    else { println!("解なし"); }
}
