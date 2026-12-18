use algovision_trace::{Action, Event};
use rust_engine::{execute, execute_with_input, run_profile};

fn check(src: &str, input: &str, expected: &str) -> Vec<Event> {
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
    events
}

#[test]
fn chars_reads_follow_source_positions_not_ordinals() {
    let events = check(
        r#"use proconio::{input, marker::Chars};
fn main(){
    input!{s: Chars}
    for (index, c) in s.iter().rev().enumerate() {
        println!("{} {}", index, *c);
        if index==1 {break;}
    }
}"#,
        "a猫🦀",
        "0 🦀\n1 猫\n",
    );
    let mut indices = vec![];
    for e in &events {
        match &e.action {
            Action::ArrayRead { index, .. } => indices.push(*index),
            Action::VariableDeclared { name, .. } if name == "index" => {
                assert!(e.flow.as_ref().is_none_or(|f| f.data.inputs.is_empty()));
            }
            Action::VariableDeclared { name, .. } if name == "c" => {
                let inputs = &e.flow.as_ref().unwrap().data.inputs;
                assert_eq!(inputs.len(), 1);
                assert!(
                    matches!(&events[inputs[0].step-1].action,Action::ArrayRead{index,..} if Some(index)==indices.last())
                );
            }
            _ => (),
        }
    }
    assert_eq!(indices, [2, 1]);
}

#[test]
fn characters_from_literals_collect_and_text() {
    check(
        r#"fn main(){
    let s:Vec<char>=vec!['a','あ'];
    for (index, c) in s.iter().enumerate() {println!("{index} {c}");}
    let v=vec!['猫';2];
    for (i,&c) in v.iter().enumerate(){println!("{i} {c}");}
    let text=String::from("é🦀z");
    let a: Vec<char>=text.chars().collect();
    for (_,c) in a.iter().copied().enumerate(){println!("{c}");}
    for (i,c) in text.chars().enumerate(){if i==1 {continue;}println!("{i} {c}");}
    for c in &s {println!("{}",*c);}
}"#,
        "",
        "0 a\n1 あ\n0 猫\n1 猫\né\n🦀\nz\n0 é\n2 z\na\nあ\n",
    );
}

#[test]
fn borrowed_integers_and_copied_values() {
    check(
        r#"fn main(){
    let a=[3,5,8];
    for (i,c) in a.iter().skip(1).enumerate(){println!("{} {}",i,*c);}
    for (_, &c) in a.iter().enumerate(){println!("{c}");}
    for (i,c) in a.iter().cloned().enumerate(){println!("{}",i+c);}
    for c in &a {println!("{}", *c);}
}"#,
        "",
        "0 5\n1 8\n3\n5\n8\n3\n6\n10\n3\n5\n8\n",
    );
    for body in [
        "let a=[1];for (_,c) in a.iter().copied().enumerate(){let x=*c;}",
        "let a=[1];for (_,&c) in a.iter().enumerate(){let x=*c;}",
        "let a=[1];for (c,c) in a.iter().enumerate(){}",
        "let a=[1];for (_,mut c) in a.iter().enumerate(){*c=2;}",
        "let a=vec!['a',1];",
        "let a=vec!['a'];let x=a.iter().sum::<i32>();",
        "for (_,c) in \"x\".chars().enumerate(){let x=*c;}",
    ] {
        assert!(execute(&format!("fn main(){{{body}}}")).is_err(), "{body}");
    }
}
