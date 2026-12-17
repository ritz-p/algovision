use algovision_trace::Action;
use rust_engine::execute;
#[test]
fn grouped_sequences() {
    let events=execute(r#"use std::collections::VecDeque;fn main(){
let mut q=VecDeque::<(usize,usize,usize)>::new();q.push_back((1,2,3));q.push_front((4,5,6));
let mut v=Vec::new();
if let Some((x,y,d))=q.pop_front(){v.push((x+d,y));}
if let Some((x,y))=Some((8,9)){v.push((x,y));}
println!("{} {} {:?} {}",q[0].2,q.len(),v,v[1].1);
let t=q.pop_back();if let Some(p)=t {println!("{:?}",p);}
if let Some((_,_,_))=q.pop_front(){println!("bad");}else{println!("empty");}
let mut r=VecDeque::new();r.push_back((1,2,3,4));while let Some((a,b,c,d))=r.pop_back(){println!("{}",a+b+c+d);}
for &(x,y) in &v{println!("{x} {y}");}
}"#).unwrap();
    assert_eq!(
        events
            .into_iter()
            .filter_map(|e| if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        [
            "3 1 [(10, 5), (8, 9)] 9",
            "(1, 2, 3)",
            "empty",
            "10",
            "10 5",
            "8 9"
        ]
    );
}
#[test]
fn tuple_width_is_stable() {
    for body in [
        "let mut v=Vec::new();v.push((1,2));v.push((1,2,3));",
        "let mut q=VecDeque::new();q.push_back((1,2,3));q.pop_back();q.push_back((1,2));",
    ] {
        assert!(execute(&format!(
            "use std::collections::VecDeque; fn main(){{{body}}}"
        ))
        .is_err());
    }
}

#[test]
fn option_changes_and_index_match() {
    let src = r#"fn main(){let mut a=Some((1,2));a=None; if a.is_none(){a=Some((2,3));}
let mut v=Vec::new();v.push(a.unwrap());match v[0]{(x,y)=>println!("{x} {y}")}}"#;
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "2 3\n"
    );
}

#[test]
fn tuple_slices_removal_and_defaults() {
    let src = r#"use std::collections::VecDeque;fn main(){
let mut v=Vec::new();v.push((1,2));v.push((3,4));let tail=v[1..2].to_vec();
let (x,y)=v.remove(0);println!("{x} {y} {:?} {:?}",v,tail);v.remove(0);
let mut q=VecDeque::new();q.push_back((5,6));let t=q.pop_front().unwrap_or((0,0));let u=q.pop_front().unwrap_or((7,8));println!("{} {} {}",t.0,u.1,v.len());
}"#;
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "1 2 [(3, 4)] [(3, 4)]\n5 8 0\n"
    );
}

#[test]
fn default_tuple_keeps_arity() {
    let src = r#"use std::collections::VecDeque;fn main(){
let mut p=Some((1,2));println!("{:?}",p.unwrap_or_default());p=None;println!("{:?}",p.unwrap_or_default());
let mut q=VecDeque::new();q.push_back((1,2,3));q.pop_front();let empty=q.pop_front();
let (a,b,c)=empty.unwrap_or_default();println!("{a} {b} {c} {:?}",q.pop_back().unwrap_or_default());
}"#;
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "(1, 2)\n(0, 0)\n0 0 0 (0, 0, 0)\n"
    );
}

#[test]
fn enumerate_binds_logical_position_separately() {
    let src = r#"use std::collections::VecDeque;fn main(){
let mut v=Vec::new();v.push((7,8));v.push((3,4));
for (i,p) in v.iter().enumerate(){println!("{i} {p:?}");}
let mut q=VecDeque::new();q.push_back((10,11,12));q.push_back((20,21,22));
for (i,&(x,_,z)) in q.iter().rev().enumerate(){println!("{i} {x} {z}");}
}"#;
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "0 (7, 8)\n1 (3, 4)\n0 20 22\n1 10 12\n"
    );
}
#[test]
fn assignment_keeps_tuple_vector_layout() {
    let src = r#"fn main(){
let mut v=Vec::new();let mut w=Vec::new();w.push((1,2));v=w.clone();
println!("{} {:?}",v.len(),v);v.push((3,4));println!("{}",v[1].1);
v=Vec::new();v.push((5,6));w=v;println!("{:?}",w);
}"#;
    let events = execute(src).unwrap();
    assert!(events.iter().any(
        |e| matches!(&e.action,Action::VariableChanged{name,..} if name=="v")
            && e.layout.as_deref() == Some("vecPairs")
    ));
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "1 [(1, 2)]\n4\n[(5, 6)]\n"
    );
    assert!(execute(&src.replace("v.push((5,6))", "v.push((5,6,7))")).is_err());
}
