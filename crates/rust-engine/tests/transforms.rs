use algovision_trace::Action;
use rust_engine::execute;
#[test]
fn payloads_and_records() {
    let src = r#"struct P{x:i32,y:i32}
 fn main(){
 let a=P{x:1,y:3};
 let b=P{x:7,..a};
 let xs=[1,4,6,2];
 let v=xs.iter().copied().find(|&x| x>2).map(|x|x+b.x).and_then(|x|Some(x*2)).unwrap();
 let no=None.map(|x|x/0).unwrap_or(5);
 let ok=Ok(4).and_then(|x|Ok(x+1)).unwrap();
 let bad=Err(7).map_err(|x|x+2);
 let code=match bad{Err(x)=>x,_=>0};
 println!("{} {} {} {} {} {}",v,b.y,no,ok,code,a.x);
 }"#;
    assert!(execute(src)
        .unwrap()
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="22 3 5 5 9 1")));
}
#[test]
fn short_circuit_and_diagnostics() {
    let trace = execute(
        "fn main(){let a=[2,0];let x=a.iter().any(|&v| 4/v==2);let y=a.iter().all(|&v|4/v>2);}",
    )
    .unwrap();
    assert_eq!(
        trace
            .iter()
            .filter(|e| matches!(&e.action, Action::ArrayRead { .. }))
            .count(),
        2
    );
    for stmt in [
        "let x=Some(2).and_then(|k|Ok(k));",
        "let x=None.map_err(|k|k);",
        "let x=Ok(1).map(|x|true);",
        "let x=[1];let y=x.iter().any(|a|a);",
        "let a=[1];let x=P{..a};",
    ] {
        assert!(
            execute(&format!("struct P{{a:i32}}fn main(){{{stmt}}}")).is_err(),
            "{stmt}"
        );
    }
}
