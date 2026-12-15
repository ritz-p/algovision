use algovision_trace::Action;
use rust_engine::execute;
#[test]
fn ownership_and_adapters() {
    let trace = execute(include_str!("../../../examples/ownership.rs")).unwrap();
    assert!(trace
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text.ends_with("得点 7"))));
    assert!(trace.iter().any(|e| e
        .flow
        .as_ref()
        .is_some_and(|f| f.data.moved == Some(("data".into(), 0)))));
    for bad in [
        "let mut a=vec![1];let b=a;a.push(2);",
        "let a=String::from(\"x\");let b=a;println!(\"{}\",a);",
        "let a=[1];for x in a.iter().step_by(0){}",
    ] {
        assert!(execute(&format!("fn main(){{{bad}}}")).is_err(), "{bad}");
    }
    let f = "fn test(a:&mut [i32],k:i32){a[0]=k;}";
    assert!(execute(&format!(
        "{f} fn main(){{let mut v=vec![2];test(&mut v,v[0]);}}"
    ))
    .is_err());
    assert!(execute("fn main(){let a=[1];let b=a;let c=a[0];}").is_ok());
}
