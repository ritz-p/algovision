use algovision_trace::Action;
use rust_engine::{execute, execute_with_input, run_profile};

fn check(src: &str, input: &str, expected: &str) {
    let events = execute_with_input(src, input).unwrap_or_else(|f| panic!("{:?}", f.error));
    let output: String = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(format!("{text}\n")),
            _ => None,
        })
        .collect();
    assert_eq!(output, expected);
    assert_eq!(
        run_profile(src, input, Default::default()).unwrap().output,
        expected
    );
}

#[test]
fn imports_and_constants() {
    check(
        r#"use std::{cmp::{min,max,Reverse},collections::{HashSet,BinaryHeap},iter::FromIterator};
use proconio::*;
use proconio::marker;
const LIM:usize=MOD-1;
const MOD:usize=998244353;
fn cap(n:usize)->usize {min(n,LIM)}
fn main(){
    input!{s:marker::Chars}
    let a=[3,1,3];
    let set=HashSet::from_iter(a.iter().cloned());
    let mut h=BinaryHeap::new();h.push(Reverse((1,2)));
    println!("{} {} {} {} {}",s[0],set.len(),max(4,9),cap(MOD),h.len());
}"#,
        "猫",
        "猫 2 9 998244352 1\n",
    );
    for code in [
        "use std::{cmp::min,fs};fn main(){}",
        "const A:usize=B;const B:usize=A;fn main(){}",
        "const A:i32=1;const A:i32=2;fn main(){}",
    ] {
        assert!(execute(code).is_err());
    }
}
#[test]
fn integer_ranges() {
    check(
        r#"fn main(){
    let n=3;
    for i in (0..n).rev(){println!("{i}");}
    for (i,n) in (2..=3).rev().enumerate(){println!("{i} {n}");}
    let v=(1..=n).collect::<Vec<usize>>();
    let s:usize=(1..n).sum();
    println!("{v:?} {s}");
    for i in (3..1).rev(){println!("bad");}
}"#,
        "",
        "2\n1\n0\n0 3\n1 2\n[1, 2, 3] 3\n",
    );
    assert!(execute("fn main(){let a=(0..=usize::MAX).collect::<Vec<_>>();}").is_err());
}

#[test]
fn declared_destinations_and_overridden_pi() {
    check(
        r#"use std::collections::{VecDeque,BTreeSet,HashSet};
const TAU:f64=2.0*PI; const PI:f64=3.0;
fn main(){
    let mut q:VecDeque<usize>=(0..3).collect();q.push_front(5);
    let mut t:BTreeSet<i32>=(0..3).rev().collect();
    let h:HashSet<i32>=(2..4).collect();
    println!("{} {} {} {}",TAU,q.pop_front().unwrap(),t.pop_first().unwrap(),h.contains(&3));
}"#,
        "",
        "6 5 0 true\n",
    );
    assert!(execute("const PI:f64=PI;fn main(){}").is_err());
}
#[test]
fn range_aggregation_records_each_step() {
    let src = "fn main(){input!{n:usize}let x=(0..n).sum::<usize>();}";
    let steps = |input| run_profile(src, input, Default::default()).unwrap().steps;
    assert_eq!(steps("10") - steps("2"), 8);
}

#[test]
fn materialized_ranges_record_each_element() {
    for expr in ["(0..n).collect::<Vec<_>>()", "Vec::from_iter((0..n).rev())"] {
        let src =
            format!("use std::iter::FromIterator;fn main(){{input!{{n:usize}}let x={expr};}}");
        let steps = |input| run_profile(&src, input, Default::default()).unwrap().steps;
        assert_eq!(steps("10") - steps("2"), 8);
    }
}
