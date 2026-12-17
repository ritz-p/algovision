use algovision_trace::Action;
use rust_engine::execute;

#[test]
fn lexical_scope_includes_forward_calls_recursion_and_macros() {
    let events = execute(
        r#"
fn value()->i32{1}
fn other()->i32{value()}
fn main(){
    println!("{} {}", value(), other());
    fn value()->i32{2}
    {
        fn value()->i32{3}
        println!("{}",format!("{}",value()));
    }
    fn even(n:i32)->bool{if n==0{true}else{odd(n-1)}}
    fn odd(n:i32)->bool{if n==0{false}else{even(n-1)}}
    println!("{} {}",value(),even(4));
}"#,
    )
    .unwrap();
    assert_eq!(
        events
            .iter()
            .filter_map(|e| match &e.action {
                Action::Output { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        ["2 1", "3", "2 true"]
    );
    assert_eq!(
        events
            .iter()
            .filter(
                |e| matches!(&e.action,Action::FunctionEntered{function,..} if function=="even")
            )
            .count(),
        3
    );
}
#[test]
fn locals_are_not_captured_or_visible_outside_their_block() {
    for body in [
        "let x=4;fn f()->i32{x}let y=f();",
        "{fn f(){}}f();",
        "fn f(){}fn f(){}",
        "fn a(){fn b(){}}b();",
        "fn f(){f();}f();",
    ] {
        assert!(execute(&format!("fn main(){{{body}}}")).is_err(), "{body}");
    }
}

#[test]
fn macro_arguments_and_stdin_resolve_local_helpers() {
    let events = execute(
        r#"
fn f()->i32{1}
fn main(){
    fn stdin()->i32{7}
    let n=stdin();
    let v=vec![if true{fn g()->i32{4} g()}else{0}];
    println!("{n} {} {} {}",if true{fn f()->i32{2} f()}else{0},
        format!("{}",if true{fn h()->i32{3} h()}else{0}),v[0]);
}"#,
    )
    .unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="7 2 3 4")));
}
#[test]
fn vector_record_bindings_do_not_cross_function_boundaries() {
    let events = execute(
        r#"
struct R{values:Vec<i32>}
impl R{fn len(&self)->i32{self.values.len() as i32}}
fn main(){
    let s=R{values:vec![1]};
    fn size(s:Vec<i32>)->i32{s.len() as i32}
    println!("{} {}",size(vec![2,3]),s.len());
}"#,
    )
    .unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="2 1")));
}
