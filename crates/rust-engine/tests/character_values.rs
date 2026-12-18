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
fn slice_and_collect_preserve_scalars() {
    check(
        r#"fn main(){
    input!{s:Chars}
    let part=&s[1..4];
    for (i,c) in part.iter().enumerate(){println!("{} {}",i,*c);}
    let tail:String=part.iter().rev().collect();
    println!("{}{}{}",s[0],tail,s[4]);
    let copy=s[1..4].iter().copied().collect::<Vec<char>>();
    println!("{}",copy.iter().collect::<String>());
}"#,
        "a猫🦀de",
        "0 猫\n1 🦀\n2 d\nad🦀猫e\n猫🦀d\n",
    );
}
#[test]
fn convert_and_append() {
    check(
        r#"fn main(){
    let s=String::from("a猫7");
    let mut v:Vec<char>=vec![];
    v.push(s.chars().nth(1).unwrap());v.push('8');
    let x=s.chars().nth(2).unwrap();
    println!("{} {} {} {}",v.iter().collect::<String>(),x as u32-48,x.to_digit(10).unwrap(),123.to_string().len());
    println!("{} {}",s.chars().rev().collect::<String>(),s.chars().nth(5).unwrap_or('?'));
}"#,
        "",
        "猫8 7 7 3\n7猫a ?\n",
    );
    for src in [
        "let s=vec!['a'];let v=s.iter().collect::<Vec<i32>>();",
        "let mut v=vec!['a'];v.push(2);",
        "let c='a'.to_digit(37);",
    ] {
        assert!(execute(&format!("fn main(){{{src}}}")).is_err());
    }
}
