fn bump(a: &mut [i32]) {
    a[0]+=1;
}

fn main() {
    let data=vec![1,2,3,4,5,6,7];
    let saved=data.clone();
    let mut owner=data;
    bump(&mut owner);
    let mut score=0;
    for x in owner.iter().copied().skip(1).step_by(2).take(3) {
        let weight=match x { 1 | 2 => 1, 3..=5 => 2, _ => 4 };
        score+=weight;
    }
    println!("元の複製 {:?} / 所有者 {:?} / 得点 {}",saved,owner,score);
}
