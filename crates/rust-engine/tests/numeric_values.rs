use rust_engine::{execute, run_profile};
#[test]
fn exact_history() {
    let src = r#"fn main(){let inf=usize::MAX;let mut a=vec![vec![inf;2];2];a[0][0]=1usize<<60;a[0][1]=inf-1;let b=i64::MAX;println!("{} {} {}",a[0][0],a[0][1],b);}"#;
    let trace = execute(src).unwrap();
    let json = serde_json::to_string(&trace).unwrap();
    for x in [
        "18446744073709551615",
        "18446744073709551614",
        "1152921504606846976",
        "9223372036854775807",
    ] {
        assert!(json.contains(&format!("\"{x}\"")));
    }
    assert_eq!(
        run_profile(src, "", Default::default()).unwrap().output,
        "1152921504606846976 18446744073709551614 9223372036854775807\n"
    );
}
#[test]
fn float_input_and_math() {
    let src = r#"use proconio::input;fn main(){input!{x:f64} let mut d=(x.powi(2)+4.0_f64*4.0).sqrt(); d/=2 as f64; if d>=2.0 {println!("{d:.3} {} {}",d.floor() as i64, -1.5+0.25);}}"#;
    assert_eq!(
        run_profile(src, "3", Default::default()).unwrap().output,
        "2.500 2 -1.25\n"
    );
    for expr in ["1.0/0.0", "(-1.0).sqrt()", "usize::MAX+1", "i64::MIN-1"] {
        assert!(execute(&format!("fn main(){{let x={expr};}}")).is_err());
    }
}
