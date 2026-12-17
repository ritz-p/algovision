use algovision_trace::Action;
use rust_engine::execute;
fn run(body: &str) -> Vec<String> {
    let src=format!("use std::collections::{{HashMap,BTreeMap,BTreeSet}};use itertools::Itertools; use std::cmp::Reverse; fn main(){{{body}}}");
    execute(&src)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn trees() {
    assert_eq!(
        run(r#"
let mut a=HashMap::new();*a.entry(3).or_insert(8)+=2; *a.entry(3).or_insert(1)+=1;
let mut b=BTreeMap::new(); b.insert(8,4);*b.entry(2).or_default()+=a[&3];b.insert(6,2);
for (&k,&v) in &b{println!("{k} {v}");}
let mut s=BTreeSet::new();s.insert(4);s.insert(2);s.insert(2);s.insert(9);
println!("{} {} {}",s.len(),s.first().unwrap(),s.range(3..9).next_back().unwrap());
println!("{} {}",b.keys().next().unwrap(),b.last_key_value().unwrap().0);
"#),
        ["2 11", "6 2", "8 4", "3 2 4", "2 8"]
    );
}
#[test]
fn sorting() {
    assert_eq!(
        run(r#"
let mut a=vec![2,1,7,4];a.sort_by(|a,b|b.cmp(a));println!("{:?}",a);
a.sort_unstable_by_key(|&x|x);
println!("{} {} {}",a.binary_search(&2).unwrap(),a.binary_search(&3).unwrap_err(),a.partition_point(|&x|x<=4));
let mut p=Vec::new();p.push((4,3));p.push((2,1));p.push((1,3));p.sort_by_key(|&(x,y)|(Reverse(y),x));
println!("{:?}",p);
"#),
        ["[7, 4, 2, 1]", "1 2 3", "[(1, 3), (4, 3), (2, 1)]"]
    );
}
#[test]
fn enumeration() {
    assert_eq!(
        run(r#"
let a=vec![1,2,3];for p in a.iter().combinations(2){println!("{:?}",p);}
println!("{} {} {}",(0..4).permutations(2).count(),(0..3).combinations(0).count(),(0..3).permutations(5).count());
for p in (0..10).permutations(10){println!("{}",p[9]);break;}
"#),
        ["[1, 2]", "[1, 3]", "[2, 3]", "12 1 0", "9"]
    );
}
