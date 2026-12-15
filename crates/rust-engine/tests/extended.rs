use algovision_trace::Action;
use rust_engine::execute;
fn output(source: &str) -> String {
    execute(source)
        .unwrap()
        .into_iter()
        .find_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .unwrap()
}
#[test]
fn text_slice_record_and_pipeline() {
    assert_eq!(
        output(include_str!("../../../examples/pipeline.rs")),
        "点列 2 [8, 16]"
    );
    assert_eq!(
        output(
            r#"fn main(){let mut t="あい".to_string();t.push_str("A");let p=&t[0..3];println!("{} {} {} {}",t,t.len(),t.chars().count(),p);}"#
        ),
        "あいA 7 3 あ"
    );
    assert_eq!(
        output(
            r#"fn main(){let a=[3,4,7];let b=a[1..].to_vec();let z=b.iter().map(|&x|x+1).sum::<i32>();println!("{}",z);}"#
        ),
        "13"
    );
}
#[test]
fn invalid_ranges_and_types() {
    for body in [
        r#"let t="あ";let bad=&t[1..];"#,
        "let a=[2];let bad=&a[0..2];",
        "let a=[2];let bad=a.iter().filter(|x|x).count();",
        "let mut s=String::new();s.push(1);",
        "let mut s=String::from(\"a\");while true{s.push_str(s);}",
    ] {
        assert!(execute(&format!("fn main(){{{body}}}")).is_err(), "{body}");
    }
}
