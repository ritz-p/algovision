use algovision_trace::Action;
use rust_engine::execute;
fn output(src: &str) -> String {
    execute(src)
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
fn pair_loops_and_variants() {
    assert_eq!(
        output(include_str!("../../../examples/branches.rs")),
        "3 10"
    );
    assert_eq!(output("fn main(){let data=[(-1,5),(8,9)]; let mut n=0;for (a,b) in data{n+=a*b;}println!(\"{} {}\",n,data[0].0);}"),"67 -1");
}
#[test]
fn variant_values() {
    assert_eq!(
        output(
            r#"fn pick(a:Option<i32>)->i32{match a {None=>0,Some(x)=>x+1}}
fn main(){let r=Err(3);let t=match r{Ok(_)=>1, Err(k)=>k};let x=match t {2=>6,3=>5,_=>0};println!("{} {} {} {} {} {:?}",pick(Some(8)),pick(None),r.is_err(),x,None.unwrap_or(4),r);}"#
        ),
        "9 0 true 5 4 Err(3)"
    );
}
#[test]
fn loops_are_local() {
    assert_eq!(
        output(
            r#"fn main(){let mut n=0; for i in 0..3{loop{n+=1;break;}continue;n+=30;}println!("{}",n);}"#
        ),
        "3"
    );
    for s in [
        "fn main(){continue;}",
        "fn f(){break;} fn main(){loop{f();}}",
        "fn main(){let n=None.unwrap();}",
        "fn main(){let t=match 3{1=>2};}",
        "fn main(){let p=[(2,3)];let x=p[0].2;}",
        "fn main(){let x=Ok(1);let y=x.is_some();}",
    ] {
        assert!(execute(s).is_err(), "{s}")
    }
}
