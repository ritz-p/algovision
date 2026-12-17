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

#[test]
fn borrowed_items_and_matrix_search() {
    assert_eq!(
        run(r#"
let mut s=BTreeSet::new();s.insert(4);for x in s.iter(){println!("{}",*x);}
let mut m=BTreeMap::new();m.insert(1,7);for (k,v) in &m{println!("{} {}",*k,*v);}
let a=vec![(1,10),(2,20)];println!("{} {}",a.binary_search_by_key(&2,|p|p.0).unwrap(),a.partition_point(|p|p.1<15));
"#),
        ["4", "1 7", "1 1"]
    );
}

#[test]
fn borrowed_tuple_keys() {
    assert_eq!(
        run(
            r#"let mut a=vec![(2,20),(1,10)];a.sort_by_key(|(x,_)|*x);println!("{}",a.binary_search_by_key(&2,|(x,_)|*x).unwrap());"#
        ),
        ["1"]
    );
}

#[test]
fn references_wildcards_and_inputs() {
    assert_eq!(
        run(
            r#"let mut s=BTreeSet::new();s.insert(4);let first=s.first().unwrap();println!("{}",*first);
let mut a=vec![3,2];a.sort_by_key(|_|0);println!("{}",a.partition_point(|_|true));
for p in a.iter().combinations(2){let x=p[0];println!("{} {}",*x,*p[1]);}"#
        ),
        ["4", "2", "3 2"]
    );
    let events = execute("fn main(){let mut a=vec![3,1];a.sort_by_key(|&x|x);}").unwrap();
    let mut count = 0;
    for event in &events {
        if matches!(&event.action,Action::VariableDeclared{name,..} if name=="x") {
            let origins = &event.flow.as_ref().unwrap().data.inputs;
            assert_eq!(origins.len(), 1);
            assert!(
                matches!(&events[origins[0].step-1].action,Action::ArrayRead{index,..} if *index==count)
            );
            count += 1;
        }
    }
    assert_eq!(count, 2);
}
