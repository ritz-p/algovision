struct Point { x: i32, y: i32 }

fn main() {
    let mut points = vec![Point { x: 1, y: 5 }, Point { x: 3, y: 4 }];
    points[1].x += points[0].x;
    let data = [1, 2, 3, 4, 5];
    let window = &data[1..=3];
    let scale = points[1].x;
    let selected = window.iter().copied().filter(|&n| n % 2 == 0).map(|n| n * scale).collect::<Vec<i32>>();
    let mut label = String::from("点");
    label.push('列');
    let mut letters = 0;
    for c in label.chars() {
        if c != ' ' { letters += 1; }
    }
    println!("{} {} {:?}", label, letters, selected);
}
