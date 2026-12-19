use algovision_trace::Action;
use rust_engine::execute;

fn source(body: &str) -> String {
    format!("use std::collections::VecDeque; fn main(){{{body}}}")
}
fn output(body: &str) -> Vec<String> {
    execute(&source(body))
        .unwrap()
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn pair_queue_keeps_both_ends_and_uses_logical_indices() {
    assert_eq!(
        output(
            r#"
 let mut q:VecDeque<(usize,usize)>=VecDeque::new();
 let x=2; let y=3;
 q.push_back((x,y)); q.push_front((x-1,y+4)); let p=(4,5); q.push_back(p);
 println!("{} {} {:?}",q.len(),q.is_empty(),q);
 let (a,b)=*q.front().unwrap(); let c=q.back().unwrap();
 println!("{a} {b} {} {} {} {}",c.0,c.1,q[1].0,q[1].1);
 let (u,v)=q[2]; let (m,n)=q.pop_back().unwrap();
 println!("{u} {v} {m} {n} {} {}",q.front().unwrap().1,q.len());
 while let Some((r,s))=q.pop_front(){println!("{r} {s}");}
 println!("{} {}",q.is_empty(),q.len());
 "#
        ),
        [
            "3 false [(1, 7), (2, 3), (4, 5)]",
            "1 7 4 5 2 3",
            "4 5 4 5 7 2",
            "1 7",
            "2 3",
            "true 0"
        ]
    );
}

#[test]
fn pair_bfs_can_append_in_a_loop_and_replay_atomic_steps() {
    let src = source(
        r#"
 let mut q=VecDeque::new();q.push_back((0,0));
 while let Some((x,y))=q.pop_front(){
   println!("{x} {y}");
   if x<2 {q.push_back((x+1,y+2));}
 }
 "#,
    );
    let trace = execute(&src).unwrap();
    let updates: Vec<_> = trace
        .iter()
        .filter_map(|e| match &e.action {
            Action::VariableChanged {
                name,
                value: algovision_trace::Value::Array(v),
            } if name == "q" => {
                assert_eq!(e.layout.as_deref(), Some("dequePairs"));
                Some(v.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        updates,
        vec![vec![0, 0], vec![], vec![1, 2], vec![], vec![2, 4], vec![]]
    );
    assert_eq!(
        output(
            r#"let mut q=VecDeque::<(i32,i32)>::new();q.push_back((-1,4));q.push_back((2,3));while let Some(p)=q.pop_back(){println!("{} {}",p.0,p.1);}"#
        ),
        ["2 3", "-1 4"]
    );
}
#[test]
fn reject_mixed_invalid_and_empty_values() {
    for body in [
        "let mut q=VecDeque::new(); q.push_back((1,2));q.push_front(3);",
        "let mut q=VecDeque::new(); q.push_back((1,2));q.pop_back();q.push_front(3);",
        "let mut q=VecDeque::new(); q.push_back(1);q.pop_front();q.push_back((2,3));",
        "let mut q:VecDeque<i32>=VecDeque::new(); q.push_back((1,2));",
        "let mut q=VecDeque::<(usize,usize)>::new(); q.push_back(1);",
        "let mut q=VecDeque::new(); q.push_back((1,2,3,4,5));",
        "let mut q=VecDeque::new(); q.push_back([1,2]);",
        "let mut q=VecDeque::new(); q.push_back((1,false));q.push_back((2,3));",
        "let mut q=VecDeque::new(); q.push_back((1,2));let x=q[1];",
        "let mut q=VecDeque::new(); q.push_back((1,2));q.pop_back();let x=q.pop_front().unwrap();",
        "let q=VecDeque::new(); q.push_back((1,2));",
    ] {
        assert!(execute(&source(body)).is_err(), "{body}")
    }
}
#[test]
fn mixed_scalar_tuple_roundtrip() {
    assert_eq!(
        output(
            r#"let mut q=VecDeque::new();q.push_back((1,false));let (x,b)=q.pop_front().unwrap();println!("{x} {b}");"#
        ),
        ["1 false"]
    );
}
#[test]
fn scalar_queue_still_handles_integer_expressions() {
    assert_eq!(
        output(
            r#"let mut q=VecDeque::new();q.push_back(3);q.push_front(1+1);for x in &q {println!("{x}");}while let Some(x)=q.pop_back(){println!("{x}");}"#
        ),
        ["2", "3", "3", "2"]
    );
}

#[test]
fn iterating_and_cloning_use_pairs() {
    assert_eq!(
        output(
            r#"let mut q=VecDeque::new();
 q.push_back((1,2));q.push_back((3,4));let mut copy=q.clone();
 copy.pop_front();
 for &(x,y) in &q {println!("{x} {y}");}
 for p in copy.iter().rev() {println!("{:?}",p);}
 println!("{} {}",q.iter().count(),copy.len());"#
        ),
        ["1 2", "3 4", "(3, 4)", "2 1"]
    );
}

#[test]
fn profile_tuple_snapshots_still_obey_cumulative_budget() {
    let src = source(
        r#"let mut q=VecDeque::new();for i in 0..1024 { q.push_back((i,i+1)); } println!("{}",q.len());"#,
    );
    let profile = |src: &str| rust_engine::run_profile(src, "", Default::default());
    assert_eq!(profile(&src).unwrap().output.trim(), "1024");
    assert!(profile(&src.replace("0..1024", "0..4097"))
        .unwrap_err()
        .message
        .contains("累積データ量"));
}
