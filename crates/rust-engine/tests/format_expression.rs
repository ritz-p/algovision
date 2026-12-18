use algovision_trace::Action;
use rust_engine::execute;
#[test]
fn formatted_values_are_strings_not_output_steps() {
    let events = execute(
        r#"fn label(x:i32)->String {format!("{{{x:03}}}")}
    fn main(){
        let a=vec![2,3];
        let tag=format!("{} {a:?} {:.2}",label(7),1.25);
        println!("{} {}",tag,format!("{:?}", "abc"));
    }"#,
    )
    .unwrap();
    let output: Vec<_> = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(output, [r#"{007} [2, 3] 1.25 "abc""#]);
    let tag = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="tag"))
        .unwrap();
    assert!(tag.flow.as_ref().unwrap().data.inputs.len() >= 2);
}
#[test]
fn format_handles_lowered_fields_and_rejects_bad_formats() {
    execute(r#"struct A{x:i32} impl A{fn tag(&self)->String{format!("{}",self.x)}} fn main(){let a=A{x:5};let s=a.tag();}"#).unwrap();
    for expr in [
        "format!()",
        r#"format!("{}")"#,
        r#"format!("}")"#,
        r#"format!("{:01025}",1)"#,
    ] {
        assert!(execute(&format!("fn main(){{let t={expr};}}")).is_err());
    }
}
