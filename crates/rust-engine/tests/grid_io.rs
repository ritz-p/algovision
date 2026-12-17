use algovision_trace::Action;
use rust_engine::execute;

#[test]
fn bool_cells_and_bit_updates() {
    let events = execute(
        r#"fn main(){
let mut a=vec![vec![false;3];2]; let b=[true,false]; a[1][1]=b[0]; a[0][1]^=true;
let mut bits=1; bits<<=4; bits^=2; bits|=1; bits&=18; bits>>=1;
if !a[1][0] && a[0][1]{print!("{bits:04} ");println!("{:?}",a);}
print!("{:04}",-2);
}"#,
    )
    .unwrap();
    let mut out = String::new();
    for e in events {
        if let Action::Output { text } = e.action {
            out.push_str(&text);
            if e.layout.as_deref() != Some("inline") {
                out.push('\n');
            }
        }
    }
    assert_eq!(
        out,
        "0009 [[false, true, false], [false, true, false]]\n-002"
    );
}
#[test]
fn invalid_cells_and_width() {
    for body in [
        "let a=vec![true,2];",
        "let mut a=[false;2];a[0]=1;",
        "let mut x=1;x<<=64;",
        r#"print!("{:09999999}",1);"#,
    ] {
        assert!(execute(&format!("fn main(){{{body}}}")).is_err());
    }
}

#[test]
fn bool_slice() {
    let src = r#"fn main(){let a=[true,false];let b=a[..].to_vec();if b[0]{println!("{:?}",b);}}"#;
    assert_eq!(
        rust_engine::run_profile(src, "", Default::default())
            .unwrap()
            .output,
        "[true, false]\n"
    );
}
