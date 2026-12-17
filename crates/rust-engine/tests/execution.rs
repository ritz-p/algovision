use algovision_trace::{Action, Event};
use rust_engine::execute;
const BUBBLE: &str = include_str!("../../../examples/bubble.rs");
fn output(events: &[Event]) -> &str {
    events
        .iter()
        .find_map(|e| match &e.action {
            Action::Output { text } => Some(text.as_str()),
            _ => None,
        })
        .expect("missing output")
}
#[test]
fn acceptance() {
    let events = execute(BUBBLE).expect("acceptance program");
    assert_eq!(output(&events), "[1, 2, 3, 5, 8]");
    let mut counts = (0, 0);
    for (idx, e) in events.iter().enumerate() {
        assert_eq!(e.step, idx + 1);
        match &e.action {
            Action::Comparison {
                left: Some(_),
                right: Some(_),
                ..
            } => {
                assert_eq!((e.at.line, e.at.column), (6, 16));
                counts.0 += 1
            }
            Action::ArraySwap { .. } => {
                assert_eq!(e.at.line, 7);
                counts.1 += 1
            }
            _ => (),
        }
    }
    assert_eq!(counts, (10, 7));
    println!("{} events, {:?}, {}", events.len(), counts, output(&events));
}
#[test]
fn variations() {
    for (input, want) in [
        ("", "[]"),
        ("42", "[42]"),
        ("0, -3, 7, -3", "[-3, -3, 0, 7]"),
        ("4,2,1", "[1, 2, 4]"),
    ] {
        let code = BUBBLE.replace("5, 3, 8, 1, 2", input);
        assert_eq!(output(&execute(&code).expect("modified")), want);
    }
    assert_eq!(
        output(&execute(&BUBBLE.replace(" > ", " < ")).expect("descending")),
        "[8, 5, 3, 2, 1]"
    );
}
#[test]
fn other_samples() {
    for (src, want) in [
        (
            include_str!("../../../examples/selection.rs"),
            "[1, 2, 3, 4, 6, 7]",
        ),
        (
            include_str!("../../../examples/insertion.rs"),
            "[-2, 0, 1, 3, 3, 6]",
        ),
    ] {
        assert_eq!(output(&execute(src).expect("sample")), want)
    }
}
#[test]
fn changes_and_scope() {
    let code = r#"fn main(){
 let mut a=vec![9,8]; let ok=false;
 if !ok {let i=3; a.push(i); } else {a.pop();}
 a[0] *= 2; a.pop(); a[1]=a[0]-3;
 println!("{:?} {}",a,ok);
 }"#;
    assert_eq!(output(&execute(code).expect("scope")), "[18, 15] false");
}
#[test]
fn vector_forms() {
    let code =
        r#"fn main(){let mut a=Vec::new(); let b=vec![4;3]; a.push(b[2]); println!("{:?}",a);}"#;
    assert_eq!(output(&execute(code).expect("Vec")), "[4]");
}
#[test]
fn nesting_limit() {
    let src = format!("fn main(){{let x={}1{};}}", "(".repeat(50), ")".repeat(50));
    assert!(execute(&src).expect_err("nesting").message.contains("32"));
}
#[test]
fn errors() {
    for (body, part) in [
        ("let x = ;", "構文"),
        ("std::fs::read(0);", "未対応"),
        ("loop {}", "上限"),
        ("while true {}", "上限"),
        ("let a=[9;10000000];", "1,024"),
        ("let a=[1];let b=a[2];", "範囲外"),
        ("let a=1; a=4;", "mut"),
    ] {
        let d = execute(&format!("fn main(){{\n {body}\n}}")).expect_err("should reject");
        assert_eq!(d.at.line, 2);
        assert!(d.message.contains(part), "{d:?}");
    }
}
#[test]
fn explorer_samples() {
    for (src, algo, expected) in [
        (
            include_str!("../../../examples/scc.rs"),
            "scc",
            "成分数 = 3　所属 = [1, 1, 1, 2, 2, 3, 3]",
        ),
        (
            include_str!("../../../examples/ford.rs"),
            "ford",
            "最大流 = 12",
        ),
        (
            include_str!("../../../examples/dinic.rs"),
            "dinic",
            "最大流 = 12",
        ),
        (
            include_str!("../../../examples/fenwick.rs"),
            "fenwick",
            "先頭 6 個の合計 = 29",
        ),
        (
            include_str!("../../../examples/lazy.rs"),
            "lazy",
            "区間和 = 33",
        ),
        (
            include_str!("../../../examples/z_algorithm.rs"),
            "z",
            "Z = [11, 0, 3, 0, 1, 0, 5, 0, 3, 0, 1]",
        ),
        (
            include_str!("../../../examples/rolling.rs"),
            "rolling",
            "一致位置 = [0, 2, 6, 8]",
        ),
    ] {
        let events = execute(src).unwrap();
        assert!(events.iter().any(|e|matches!(&e.action,Action::ArrayCreated{hint:Some(h),..} if h.fields.get("algorithm").is_some_and(|x|x==algo))),"{algo}");
        assert_eq!(
            events.iter().rev().find_map(|e| match &e.action {
                Action::Output { text } => Some(text.as_str()),
                _ => None,
            }),
            Some(expected)
        );
    }
}
#[test]
fn bitwise_operators_and_limits() {
    let events =
        execute("fn main(){println!(\"{} {} {} {} {}\",5&3,5|3,5^3,3<<2,(-4)>>1);}").unwrap();
    assert_eq!(output(&events), "1 7 6 12 -2");
    assert_eq!(
        output(&execute(r#"fn main(){println!("{}",1<<53);}"#).unwrap()),
        "9007199254740992"
    );
    for expr in ["1<<64", "1>>-1", "2<<63", "4<<63"] {
        assert!(
            execute(&format!("fn main(){{let a={expr};}}")).is_err(),
            "{expr}"
        );
    }
}
#[test]
fn additional_collections_and_iteration() {
    let src = r#"use std::collections::{BinaryHeap,HashSet};
 fn main(){
 let mut heap=BinaryHeap::new();let mut seen=HashSet::new();
 let data=[2,5,2,4]; for &v in data.iter() { if seen.insert(v) {heap.push(v);} }
 let top=*heap.peek().unwrap(); let mut out=vec![];
 while let Some(x)=heap.pop(){out.push(x);}
 let mut pair=(top,0);let (a,b)=pair;
 for (i,v) in out.iter().copied().rev().enumerate(){pair.1+=v*i;}
 let sum=out.iter().sum::<i32>();let removed=seen.remove(&2);
 println!("{:?} {} {} {} {} {} {}",out,a+b,pair.1,sum,removed,seen.contains(&2),seen.len());
 }"#;
    assert_eq!(
        output(&execute(src).unwrap()),
        "[5, 4, 2] 5 14 11 true false 2"
    );
    for bad in [
        "let mut h=BinaryHeap::new();let x=h.pop().unwrap();",
        "let t=(1,2); let x=t.2;",
        "let s=HashSet::new();s.insert(2);",
        "let v=[2];for x in v.iter().enumerate() {}",
    ] {
        assert!(execute(&format!("fn main(){{{bad}}}")).is_err());
    }
}
#[test]
fn longer_history() {
    let t = execute("fn main(){let mut x=0;for i in 0..5500{x+=1;}println!(\"{}\",x);}").unwrap();
    assert!(t.len() > 20000);
    assert_eq!(output(&t), "5500");
}
