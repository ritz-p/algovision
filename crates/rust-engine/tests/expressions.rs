use algovision_trace::Action;
use rust_engine::{execute, execute_with_input, run_profile, Config};

fn verify(src: &str, input: &str, expected: &str) {
    let events = execute_with_input(src, input).unwrap_or_else(|e| panic!("{:?}", e.error));
    let lines = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(lines.join("\n"), expected);
    for light in [false, true] {
        let r = run_profile(
            src,
            input,
            Config {
                light,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(r.output, format!("{expected}\n"));
    }
}
#[test]
fn annotated_parse_in_selected_arm() {
    verify(
        r#"fn main() {
            let flag: bool = if true { "true".parse().unwrap() } else { false };
            let other: bool = if false { "bad".parse().unwrap() } else if flag {
                let s = "false"; s.parse().unwrap()
            } else { true };
            println!("{} {}", flag, other);
        }"#,
        "",
        "true false",
    );
}
#[test]
fn prefix_sum_with_shadowed_result() {
    let src = r#"use proconio::{input,marker::Chars};
fn main() {
    input!{
        n: usize,
        s: Chars
    };
    let mut res = 0;
    let mut d = vec![0;n+1];
    for i in 0..n{
        let add = if s[i] == '1' { 1 } else { 0 };
        d[i+1] = d[i] + add;
    }
    let m = d[n];
    let mut res = 0;
    for i in m..=n{
        res = res.max(d[i] - d[i-m]);
    }
    println!("{}",res)
}"#;
    for (input, out) in [("5 10101", "2"), ("1 1", "1"), ("3 000", "0")] {
        verify(src, input, out);
    }
    let failure = execute_with_input(&src.replace("0..n", "0..=n"), "5 10101").unwrap_err();
    assert!(failure.error.message.contains("範囲外"));
}
#[test]
fn shadowing_evaluates_rhs_first_and_resets_move_and_mutability() {
    verify(
        r#"fn main(){
        let a=vec![4];let a=a;let old=a;let a=old[0]+1;
        let mut a=a+1;a+=1;
        {let a=a*3;let a=a==21;println!("{}",a);}
        let (a,b)=(a+1,a);println!("{} {}",a,b);
    }"#,
        "",
        "true\n8 7",
    );
    assert!(execute("fn main(){let mut x=0;let x=x+1;x=4;}")
        .unwrap_err()
        .message
        .contains("let mut"));
    assert!(execute("fn main(){let (x,x)=(1,2);}").is_err());
}
#[test]
fn shadowing_a_mutable_parameter_preserves_the_original_writeback() {
    verify(
        r#"fn change(x:&mut i32){*x+=2;let x=99;println!("{}",x);}
        fn main(){let mut x=3;change(&mut x);println!("{}",x);}"#,
        "",
        "99\n5",
    );
}
#[test]
fn selected_if_arm_preserves_initializer_shape() {
    let src = r#"fn main() {
        let (a, b) = if true { (1, 2) } else { (3, 4) };
        let pair = if a > b { (0, 0) } else if b == 2 {
            let x = a + b;
            (x, b)
        } else { (1 / 0, 0) };
        let (c, d) = if false { (1 / 0, 2) } else { ((pair.0, pair.1)) };
        println!("{} {} {} {}", a, b, c, d);
    }"#;
    verify(src, "", "1 2 3 2");
}
#[test]
fn selected_if_arm_runs_side_effects_once() {
    let src = r#"use std::collections::BinaryHeap;
    fn main() {
        let mut v = BinaryHeap::new();
        v.push(3);
        v.push(5);
        let pair = if false { (0, v.pop().unwrap()) } else { (v.pop().unwrap(), v.len()) };
        println!("{} {} {}", pair.0, pair.1, v.len());
    }"#;
    verify(src, "", "5 1 1");
}
#[test]
fn select_only_the_taken_branch() {
    let src = r#"fn pick(x:i32)->i32 {
        return if x==0 { 3 } else if x>1 { let y=x+1; y*2 } else { 1 };
    }
    fn main(){
        let mut d=vec![0;3];
        for i in 0..3 { d[i]=if i==1 {pick(0)} else {pick(i+1)}; }
        let x=7;
        let t=if true { let x=x+1; x } else { d[5] };
        let k=x+(if false {1/0} else {t});
        println!("{:?} {} {}",d,x,k);
    }"#;
    verify(src, "", "[1, 3, 8] 7 15");
    assert!(execute("fn main(){let a=if true {1};}")
        .unwrap_err()
        .message
        .contains("else"));
    assert!(execute("fn main(){let a=if true {1;}else{0};}").is_err());
}
#[test]
fn selection_keeps_guard_and_chosen_dependencies() {
    let ev = execute("fn main(){let x=3;let y=4;let x=if y>0{x}else{y};}").unwrap();
    let last = ev
        .iter()
        .rev()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="x"))
        .unwrap();
    let origins = &last.flow.as_ref().unwrap().data.inputs;
    assert!(origins.iter().any(|o| matches!(
        &ev[o.step - 1].action,
        Action::ConditionEvaluated { result: true }
    )));
    assert!(origins.iter().any(
        |o| matches!(&ev[o.step-1].action, Action::VariableDeclared{name,..} if name=="x")
            && o.step < last.step
    ));
    assert!(ev
        .iter()
        .any(|e| matches!(e.action, Action::LineExecuted) && e.at.column > 36));
}
#[test]
fn collect_unicode_and_cast_bool() {
    let src = r#"fn main(){
        let s=String::from("10猫🌸");
        let s:Vec<char>=s.chars().collect();
        let mut t="01".chars().collect::<Vec<char>>();
        t[0]=s[3];
        let a=(s[0]=='1') as usize;
        let b=(s[1]=='1') as i32;
        println!("{} {} {} {:?} {:?}",a,b,s.len(),s,t);
    }"#;
    verify(src, "", "1 0 4 ['1', '0', '猫', '🌸'] ['🌸', '1']");
    assert!(execute("fn main(){let x=true as f64;}").is_err());
    assert!(execute(r#"fn main(){let x="ab".chars().collect::<Vec<u8>>();}"#).is_err());
    assert!(execute(r#"fn main(){let x:Vec<usize>="ab".chars().collect();}"#).is_err());
}
#[test]
fn rectangular_and_ragged_character_rows() {
    let src = r#"fn main(){input!{s:[Chars;2]} println!("{:?}",s);}"#;
    verify(src, "01 猫犬", "[['0', '1'], ['猫', '犬']]");
    verify(src, "01 猫", "[['0', '1'], ['猫']]");
}
#[test]
fn distinguish_chars_from_bytes() {
    let src = r#"use proconio::{input,marker::{Bytes,Chars}};
    fn main(){input!{mut s:Chars,b:Bytes} s[0]='0';println!("{:?} {:?}",s,b);}"#;
    verify(src, "11 01", "['0', '1'] [48, 49]");
    let report = run_profile(
        src,
        "11 01",
        Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report.arrays.iter().any(|a| a.name == "s" && a.chars));
    assert!(report.arrays.iter().any(|a| a.name == "b" && !a.chars));
    assert!(report
        .changes
        .iter()
        .any(|c| c.2 == "s" && c.4 == Some(0) && c.5 == "'0'"));
}

#[test]
fn contest_methods_and_format_capture() {
    verify(
        r#"fn main(){
        let mut a = vec![3,5,1,2,3];
        a.sort();
        println!("{{{a:?}}}");
        a.reverse();
        println!("{a:?}");
        a.sort_unstable();
        let n = (-3_i64).abs().pow(2);
        println!("{n} {} {n}", a[0].abs_diff(a[4]));
    }"#,
        "",
        "{[1, 2, 3, 3, 5]}\n[5, 3, 3, 2, 1]\n9 4 9",
    );
    verify(
        r#"use proconio::{input,marker::Chars};
    fn main(){input!{mut s: Chars} s.sort(); s.reverse(); println!("{}",s[0]);}"#,
        "a猫b",
        "猫",
    );
    for bad in [
        "2_i64.pow(64)",
        "2_i64.pow(-1)",
        "18446744073709551615_u64.abs_diff(-1)",
    ] {
        assert!(execute(&format!("fn main(){{let x={bad};}}")).is_err());
    }
    assert!(execute("fn main(){ let a = [2,1]; a.sort(); }").is_err());
}

#[test]
fn cast_integer_widths_and_exponents() {
    verify(
        r#"fn main(){let n=3;let a=5_i64.pow(n as u32);println!("{a} {} {} {}",257 as u8,255 as i8,(-1) as u32);}"#,
        "",
        "125 1 -1 4294967295",
    );
    verify(
        r#"fn main(){ let x=(-1) as u64; println!("{x}"); }"#,
        "",
        "18446744073709551615",
    );
}

#[test]
fn adjacent_runs_and_join() {
    verify(
        r#"use itertools::Itertools; fn main(){let mut a=vec![3,3,1,3,3];a.dedup();println!("{}",a.iter().join(" / "));a.sort();a.dedup();println!("{}",a.iter().join(","));}"#,
        "",
        "3 / 1 / 3\n1,3",
    );
    assert!(execute("fn main(){ let mut a=[1,1]; a.dedup(); }").is_err());
}
