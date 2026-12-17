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

#[test]
fn accessor_references_and_option_reassignment() {
    assert_eq!(
        run(r#"
let mut s=BTreeSet::new();s.insert(2);s.insert(4);
let mut x=*s.first().unwrap();x+=1;
let mut p=s.first();p=None;println!("{x} {}",p.is_none());p=s.last();
let r=p.unwrap();println!("{}",*r);
let mut q=None;q=s.first();let mut y=*q.unwrap();y+=5;println!("{y}");
let mut empty=s.range(5..).next();empty=s.last();let z=empty.unwrap();println!("{}",*z);
"#),
        ["3 true", "4", "7", "4"]
    );
}
#[test]
fn tuple_comparators_use_all_fields() {
    assert_eq!(
        run(r#"
let mut a=vec![(2,20),(1,11),(1,10)];
a.sort_by(|a,b|a.cmp(b));
for &(x,y) in &a{println!("{x} {y}");}
let mut v=Vec::new();v.push((1,1,1));v.push((1,2,1));v.push((1,1,3));
v.sort_unstable_by(|a,b|b.cmp(a));println!("{:?}",v);
"#),
        ["1 10", "1 11", "2 20", "[(1, 2, 1), (1, 1, 3), (1, 1, 1)]"]
    );
}
#[test]
fn ordered_bindings_read_only_the_current_source_cells() {
    let events = execute(
        r#"use std::collections::{BTreeMap,BTreeSet};fn main(){
let mut s=BTreeSet::new();s.insert(2);s.insert(1);
for x in &s{println!("{}",*x);}
let mut m=BTreeMap::new();m.insert(2,20);m.insert(1,10);m.insert(3,30);
for (k,v) in m.range(2..).rev(){println!("{} {}",*k,*v);}
for z in m.values().rev(){println!("{}",*z);break;}
}"#,
    )
    .unwrap();
    let mut reads = Vec::new();
    for e in &events {
        let Action::VariableDeclared { name, .. } = &e.action else {
            continue;
        };
        let inputs = &e.flow.as_ref().unwrap().data.inputs;
        assert_eq!(inputs.len(), 1, "{name}");
        let read = &events[inputs[0].step - 1];
        let Action::ArrayRead {
            name: source,
            index,
            ..
        } = &read.action
        else {
            panic!("missing read for {name}")
        };
        let origin = read.flow.as_ref().unwrap().data.inputs[0];
        assert_eq!(origin.index, Some(*index));
        reads.push((name.as_str(), source.as_str(), *index));
    }
    assert_eq!(
        reads,
        [
            ("x", "s", 0),
            ("x", "s", 1),
            ("k", "m", 4),
            ("v", "m", 5),
            ("k", "m", 2),
            ("v", "m", 3),
            ("z", "m", 5)
        ]
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e.action, Action::ArrayRead { .. }))
            .count(),
        reads.len()
    );
}
