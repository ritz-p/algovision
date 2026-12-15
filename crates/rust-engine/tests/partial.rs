use algovision_trace::Action;
use rust_engine::{execute, execute_recorded};
#[test]
fn preserve_prefix() {
    for bad in ["a[3]", "1/0", "fail(0)"] {
        let e = execute_recorded(&format!(
            "fn fail(x:i32)->i32{{1/x}} fn main(){{let a=[2];let k=4;let z={bad};}}"
        ))
        .unwrap_err();
        assert!(e
            .history
            .iter()
            .any(|x| matches!(&x.action,Action::VariableDeclared{name,..} if name=="k")));
        assert!(!e
            .history
            .iter()
            .any(|e| matches!(e.action, Action::ExecutionFinished)));
    }
    assert!(execute_recorded("fn main(").unwrap_err().history.is_empty());
}
#[test]
fn methods_and_types() {
    let s = include_str!("../../../examples/methods.rs");
    assert!(execute(s)
        .unwrap()
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="得点! 14")));
    for bad in [
        s.replace("mut c =", "c ="),
        s.replace("larger(4, 2)", "larger(true, false)"),
        s.replace("Keep,", "Keep(i32),"),
        s.replace("&mut String", "&String"),
    ] {
        assert!(execute(&bad).is_err())
    }
}
#[test]
fn receiver_inside_macros() {
    let src = r#"struct Counter { value:i32 } impl Counter { fn show(&self) { let a=vec![self.value,(self.value+1)]; println!("{} {:?}", self.value,a); } } fn main(){let c=Counter{value:7};c.show();}"#;
    assert!(execute(src)
        .unwrap()
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="7 [7, 8]")));
}
#[test]
fn enums_in_macros_and_method_chains() {
    let src = r#"enum Mode{Keep, Double} struct Counter {value:i32}
impl Counter{
 fn get(&self)->i32{self.value}
 fn twice(&self)->i32{self.get()*2}
 fn add(&mut self){self.value+=1;}
 fn update(&mut self){ self.add(); }
}
fn main(){
 let mut c=Counter{value:6};
 c.update();
 let m=Mode::Double;
 let tags=vec![Mode::Keep,Mode::Double];
 println!("{} {} {:?}",m==Mode::Double,c.twice(),tags);
}"#;
    assert!(execute(src)
        .unwrap()
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="true 14 [0, 1]")));
    assert!(execute(&src.replace("update(&mut self)", "update(&self)")).is_err());
}
