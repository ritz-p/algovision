fn score(x: i32) -> Result<i32, i32> {
    if x < 0 { return Err(x); }
    Ok(x * 2)
}

fn main() {
    let pairs = vec![(1, 3), (-1, 5), (2, -4), (3, 2), (0, 1)];
    let mut total = 0;
    let mut last = None;
    for (key, value) in pairs.iter().copied() {
        if key == 0 { break; }
        if key < 0 { continue; }
        match score(value) {
            Ok(points) => {
                total += points;
                last = Some(key);
            }
            Err(_) => continue,
        }
    }
    let id = match last { Some(k) => k, None => 0 };
    println!("{} {}", id, total);
}
