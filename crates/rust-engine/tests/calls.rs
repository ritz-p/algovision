use algovision_trace::{Action, Value};
use rust_engine::execute;
const QUICK: &str = include_str!("../../../examples/quick_sort.rs");
const MERGE: &str = include_str!("../../../examples/merge_sort.rs");
const FIB: &str = include_str!("../../../examples/fibonacci.rs");

fn output(src: &str) -> String {
    execute(src)
        .expect("execution")
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}
#[test]
fn tree_is_balanced_and_arguments_are_preserved() {
    let events = execute(FIB).expect("fib");
    let mut path = vec![];
    let mut count = 0;
    let mut depth = 0;
    for e in events {
        match e.action {
            Action::FunctionEntered {
                function,
                id,
                parent,
                args,
            } => {
                assert_eq!(parent, *path.last().unwrap_or(&0));
                assert_eq!(function, "fib");
                if path.is_empty() {
                    assert_eq!(args, vec![("n".into(), Value::Int(5))]);
                }
                assert_eq!(e.scope, id);
                path.push(id);
                count += 1;
                depth = depth.max(path.len());
            }
            Action::FunctionReturned { id, result, .. } => {
                assert_eq!(path.pop(), Some(id));
                assert_eq!(e.scope, id);
                if path.is_empty() {
                    assert_eq!(result, Some(Value::Int(5)));
                }
            }
            _ => (),
        }
    }
    assert!(path.is_empty());
    assert_eq!((count, depth), (15, 5));
}
#[test]
fn sorts_follow_edited_arguments() {
    for source in [QUICK, MERGE] {
        for (input, expected) in [
            ("4, 2, 6, 1, 3, 7, 5", "[1, 2, 3, 4, 5, 6, 7]"),
            ("", "[]"),
            ("8", "[8]"),
            ("4,-2,0,4,-2", "[-2, -2, 0, 4, 4]"),
            ("3,2,1", "[1, 2, 3]"),
        ] {
            assert_eq!(
                output(&source.replace("4, 2, 6, 1, 3, 7, 5", input)),
                expected
            );
        }
    }
}
#[test]
fn calls_have_local_scopes_and_unwind_loops() {
    let src = r#"fn main(){let n=99;show(f(6));println!("{}",n);}
 fn show(n:i32){println!("{}",n);return;println!("wrong");}
 fn f(n:i32)->i32{while n>0 { for i in 0..n {if i==0 {return n*f(n-1);}}} 1}"#;
    assert_eq!(output(src), "72099");
    assert!(
        execute("fn main(){let secret=5;let v=f();} fn f()->i32{secret}")
            .expect_err("no capture")
            .message
            .contains("secret")
    );
}
#[test]
fn mutual_recursion_and_values() {
    assert_eq!(
        output(
            r#"fn even(x:i32)->bool{if x==0{return true;}odd(x-1)}
 fn odd(x:i32)->bool{if x==0{return false;}even(x-1)}
 fn main(){println!("{}",even(8));}"#
        ),
        "true"
    );
    assert_eq!(
        output(
            r#"fn add(mut a:Vec<i32>,n:i32)->Vec<i32>{a.push(n);a}
 fn main(){let a=vec![1];let b=add(a,2);println!("{:?}",b);}"#
        ),
        "[1, 2]"
    );
}
#[test]
fn diagnostics_and_depth_limit() {
    for (src, msg) in [
        ("fn f(){f();} fn main(){f();}", "32"),
        ("fn f(x:i32){}fn main(){f();}", "引数"),
        ("fn f(x:i32){}fn main(){f(true);}", "型"),
        ("fn f()->i32{true} fn main(){f();}", "型"),
        ("fn f()->i32{} fn main(){f();}", "戻り値"),
        ("fn main(){let a=f();}fn f(){}", "戻り値"),
        ("fn main(){}fn main(){}", "重複"),
        ("fn main(){missing();}", "未定義"),
    ] {
        assert!(execute(src).expect_err(src).message.contains(msg), "{src}");
    }
}
