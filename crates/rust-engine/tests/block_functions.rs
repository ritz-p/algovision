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
