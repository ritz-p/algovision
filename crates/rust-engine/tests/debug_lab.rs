use algovision_trace::Action;
use rust_engine::{execute_with_input, run_profile, Config};
fn check(src: &str, input: &str, output: &str) {
    let trace = execute_with_input(src, input).unwrap();
    let actual = trace
        .iter()
        .filter_map(|e| {
            if let Action::Output { text } = &e.action {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(actual, output);
    assert_eq!(
        run_profile(src, input, Config::default()).unwrap().output,
        format!("{output}\n")
    );
}
#[test]
fn fold_preserves_borrowed_items_through_adaptors() {
    check(
        r#"fn main(){
            let a=[1,2,3];
            let t=a.iter().skip(1).fold(0,|s,x|s+*x);
            let u=a[..].iter().rev().take(3).step_by(2).fold(0,|s,x|s*10+*x);
            let v=a.iter().filter(|&&x|x>1).take(1).fold(0,|s,x|s+*x);
            let w=a.iter().skip(1).copied().fold(0,|s,x|s+x);
            let rows=[[1,2],[3,4]];
            let z=rows.iter().flat_map(|row|row.iter()).fold(0,|s,x|s+*x);
            println!("{} {} {} {} {}",t,u,v,w,z);
        }"#,
        "",
        "5 31 2 5 10",
    );
    for iter in [
        "iter().copied().skip(1)",
        "iter().rev().cloned()",
        "into_iter().take(1)",
        "iter().map(|&x|x+1)",
    ] {
        let source = format!("fn main(){{let a=[1,2,3];let t=a.{iter}.fold(0,|s,x|s+*x);}}");
        assert!(execute_with_input(&source, "").is_err(), "{iter}");
        assert!(
            run_profile(&source, "", Config::default()).is_err(),
            "{iter}"
        );
    }
}
#[test]
fn slices_and_iterators() {
    check(
        r#"fn main(){let a=[1,2,3];let t=a.iter().fold(0,|s,x|s+*x);println!("{}",t);}"#,
        "",
        "6",
    );
    assert!(execute_with_input(
        "fn main(){let m=[[1,2],[3,4]];let x=m.iter().sum::<i32>();}",
        ""
    )
    .is_err());
    check(
        r#"fn total(s:&[i32])->i32{s.iter().fold(0,|sum,&x|sum+x)}
 fn main(){let a=[1,2,3,4];
 let b=a[1..=2].iter().flat_map(|&x|[x,x+1]).collect::<Vec<_>>();
 let z=a.iter().copied().reduce(|x,y|x.max(y)).unwrap();
 let s=total(&a[1..]);
 let matrix=[[1,2],[3,4]];
 let m=matrix.iter().flat_map(|row|row.iter().copied()).sum::<i32>();
 println!("{:?} {} {} {}",b,z,s,m);}"#,
        "",
        "[2, 3, 3, 4] 4 9 10",
    );
    check(
        r#"fn main(){let a=[1,2];let x=a[1..1].iter().copied().reduce(|x,y|x+y);println!("{}",x.is_none());}"#,
        "",
        "true",
    );
    for expr in [
        "a[..3].iter().sum::<i32>()",
        "a.iter().fold(0,|x|x)",
        "a.iter().flat_map(|&x|0..9000).count()",
    ] {
        assert!(execute_with_input(&format!("fn main(){{let a=[1,2];let b={expr};}}"), "").is_err())
    }
}
#[test]
fn clone_preserves_input_tuple_rows() {
    check(
        r#"fn main(){
            input! { edges: [(usize,usize);2], weighted: [(usize,usize,i64);2] }
            let copy=edges.clone();
            let triples=weighted.clone();
            let (u,v,w)=triples[1];
            let mut sum=0;
            for &(_,_,cost) in &triples { sum+=cost; }
            println!("{} {} {} {} {} {}",copy.len(),copy[1].1,u,v,w,sum);
        }"#,
        "1 2 2 3 1 2 7 2 3 9",
        "2 3 2 3 9 16",
    );
}
#[test]
fn cube_and_tuples() {
    check(
        r#"use proconio::{input,marker::Usize1};fn main(){
 input!{n:usize,mut cube:[[[usize;2];2];n]}
 cube[1][1][0]+=2;
 input!{n:usize,edges:[(Usize1,Usize1,i64);n]}
 let (i,j,k)=edges[0];let mut total=0;
 for &(u,v,w) in &edges{total+=w;}
 println!("{} {} {} {} {}",cube[1][1][0],edges[1].2,i,total,cube[0][1].len());}"#,
        "2 1 2 3 4 5 6 7 8 2 1 2 8 2 3 9",
        "9 9 0 17 2",
    );
    for src in [
        "fn main(){input!{a:[[[i32;1];1];1]}let b=a[0][1][0];}",
        "fn main(){input!{a:[[[usize;100];100];100]}}",
    ] {
        assert!(execute_with_input(src, "1").is_err());
    }
}
#[test]
fn snapshot_before_unsampled_write() {
    let src = r#"fn f(n:i32)->i32{n+1}
fn main(){
 let mut a=vec![0;5];
 for i in 0..5 {
 a[i]=f(i);
 }
 println!("{:?}",a);
}"#;
    let c = Config {
        light: true,
        ..Default::default()
    };
    let full = run_profile(src, "", c.clone()).unwrap();
    let at = full
        .changes
        .iter()
        .find(|x| x.2 == "a" && x.4 == Some(2))
        .unwrap()
        .0;
    let partial = run_profile(
        src,
        "",
        Config {
            at,
            interval: 100,
            ..c.clone()
        },
    )
    .unwrap();
    assert_eq!(partial.arrays[0].data, [1, 2, 3, 0, 0]);
    assert_eq!(partial.steps, at);
    assert!(partial.stopped);
    assert_eq!(full.functions["f"].hits, 5);
    assert_eq!(full.lines[&5].hits, 5);
    assert_eq!(
        full.functions.values().map(|x| x.steps).sum::<usize>(),
        full.steps
    );
    assert!(run_profile(
        src,
        "",
        Config {
            at: full.steps + 1,
            ..c
        }
    )
    .is_err());
}
