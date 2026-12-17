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

#[test]
fn search_isolates_probes_but_keeps_result_dependencies() {
    let events = execute("fn main(){let a=vec![1,2,3];let t=3;let i=a.binary_search_by_key(&t,|&x|x).unwrap();let j=a.partition_point(|&x|x<t);}").unwrap();
    let mut probes = Vec::new();
    let mut results = Vec::new();
    for e in &events {
        let Action::VariableDeclared { name, .. } = &e.action else {
            continue;
        };
        let inputs = &e.flow.as_ref().unwrap().data.inputs;
        match name.as_str() {
            "x" => {
                assert_eq!(inputs.len(), 1);
                let Action::ArrayRead { name, index, .. } = &events[inputs[0].step - 1].action
                else {
                    panic!("expected a probe read")
                };
                assert_eq!(name, "a");
                probes.push(*index);
            }
            "i" => {
                assert!(inputs.iter().any(|o|matches!(&events[o.step-1].action,Action::VariableDeclared{name,..} if name=="t")));
                assert_eq!(inputs.iter().filter(|o|matches!(&events[o.step-1].action,Action::VariableDeclared{name,..} if name=="x")).count(),2);
                results.push(name.as_str());
            }
            "j" => {
                assert_eq!(
                    inputs
                        .iter()
                        .filter(|o| matches!(
                            events[o.step - 1].action,
                            Action::ConditionEvaluated { .. }
                        ))
                        .count(),
                    2
                );
                results.push(name.as_str());
            }
            _ => {}
        }
    }
    assert_eq!(probes, [1, 2, 1, 2]);
    assert_eq!(results, ["i", "j"]);
}

#[test]
fn enumerated_cells_follow_the_selected_reads_in_order() {
    let events = execute(
        r#"use itertools::Itertools;fn main(){
        let a=vec![3,3,3];
        for p in a.iter().combinations(1){println!("{}",*p[0]);}
        for p in a.iter().permutations(2){println!("{}",*p[0]);}
    }"#,
    )
    .unwrap();
    let mut rows = Vec::new();
    for e in &events {
        if !matches!(&e.action, Action::ArrayCreated{name,..} if name=="p") {
            continue;
        }
        let data = &e.flow.as_ref().unwrap().data;
        assert_eq!(data.inputs.len(), data.cells.len());
        let mut row = Vec::new();
        for (cell, origin) in data.cells.iter().zip(&data.inputs) {
            assert_eq!(cell, &[*origin]);
            let Action::ArrayRead { name, index, .. } = &events[origin.step - 1].action else {
                panic!("expected a source read")
            };
            assert_eq!(name, "a");
            row.push(*index);
        }
        rows.push(row);
    }
    assert_eq!(
        rows,
        [
            vec![0],
            vec![1],
            vec![2],
            vec![0, 1],
            vec![0, 2],
            vec![1, 0],
            vec![1, 2],
            vec![2, 0],
            vec![2, 1]
        ]
    );
}

#[test]
fn record_methods_take_precedence_over_collection_builtins() {
    let events = execute(
        r#"
    struct S { x:i32 }
    impl S {
        fn partition_point(&self,n:i32)->i32 {self.x+n}
        fn sort_by_key(&mut self,n:i32){self.x+=n;}
        fn or_insert(&self,n:i32)->i32 {self.x*n}
        fn or_default(&mut self){self.x+=1;}
    }
    fn main(){
        let mut s=S{x:3};
        println!("{}",s.partition_point(2));
        s.sort_by_key(4);
        s.or_default();
        println!("{}",s.or_insert(2));
    }"#,
    )
    .unwrap();
    let outputs: Vec<_> = events
        .into_iter()
        .filter_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(outputs, ["5", "16"]);
}

#[test]
fn stored_map_lookup_keeps_the_value_and_key_origins() {
    for map in ["BTreeMap", "HashMap"] {
        let events = execute(&format!(
            r#"use std::collections::{map};
            fn main() {{
                let mut m={map}::new();
                m.insert(1,7);
                let k=1;
                let p=m.get(&k);
                println!("{{}}",p.unwrap());
                let q=m.get(&2);
                println!("{{}}",q.is_none());
            }}"#
        ))
        .unwrap();
        let reads: Vec<_> = events
            .iter()
            .filter(|e| matches!(&e.action,Action::ArrayRead{name,..} if name=="m"))
            .collect();
        assert_eq!(reads.len(), 1, "{map}");
        let read = reads[0];
        let data = &read.flow.as_ref().unwrap().data;
        assert_eq!(data.inputs.len(), 1);
        let value = data.inputs[0];
        assert_eq!(value.index, Some(1));
        assert!(
            matches!(&events[value.step-1].action,Action::VariableChanged{name,..} if name=="m")
        );
        assert_eq!(data.indices.len(), 1);
        let key = data.indices[0];
        assert!(
            matches!(&events[key.step-1].action,Action::VariableDeclared{name,..} if name=="k")
        );
        let stored = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="p"))
            .unwrap();
        let inputs = &stored.flow.as_ref().unwrap().data.inputs;
        assert!(inputs.contains(&key));
        assert!(inputs.iter().any(|origin| origin.step == read.step));
    }
}
