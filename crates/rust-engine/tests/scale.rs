use rust_engine::{execute, run_profile, Config};

#[test]
fn standard_io_and_matrix() {
    let src = r#"use std::io::{self,Read};
 fn main(){let mut buf=String::new();io::stdin().read_to_string(&mut buf).unwrap();
 let mut it=buf.split_whitespace();
 let n:usize=it.next().unwrap().parse().unwrap();
 let a:Vec<i32>=(0..n).map(|_|it.next().unwrap().parse::<i32>().unwrap()).collect();
 println!("{}",a[n-1]);}"#;
    let input = format!("18000 {}", "4 ".repeat(18000));
    assert_eq!(
        run_profile(src, &input, Config::default()).unwrap().output,
        "4\n"
    );
    let matrix = r#"use proconio::input;fn main(){input!{n:usize,a:[[usize;n];n]};println!("{}",a[n-1][n-1]);}"#;
    let data = run_profile(
        matrix,
        &format!("40 {}", "5 ".repeat(1600)),
        Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((data.arrays[0].cols, data.arrays[0].data.len()), (40, 1600));
    assert_eq!(data.output, "5\n");
}

#[test]
fn profile_large() {
    let src = "use proconio::input;fn main(){input!{n:usize,a:[usize;n]};println!(\"{}\",a[n-1]);}";
    let input = format!("200000 {}", "3 ".repeat(200000));
    assert!(execute("fn main(){let a=[0;8193];}").is_err());
    let fast = run_profile(src, &input, Config::default()).unwrap();
    assert_eq!(fast.output, "3\n");
    assert!(fast.arrays.is_empty() && fast.changes.is_empty());
    let light = run_profile(
        src,
        &input,
        Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(light.arrays[0].data.len(), 200000);
    assert_eq!(light.steps, fast.steps);
    assert!(run_profile("fn main(){let a=[0;400001];}", "", Config::default()).is_err());
}
#[test]
fn limits_and_filters() {
    let src="fn main(){\nlet mut a=vec![vec![0;50];50];\nfor i in 0..10 {\n a[i][i]=i;\n}\nprintln!(\"{}\",a[9][9]);}";
    let r = run_profile(
        src,
        "",
        Config {
            light: true,
            interval: 3,
            variable: "a".into(),
            function: "main".into(),
            line: 3,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.matched, 10);
    assert_eq!(r.changes.len(), 4);
    assert_eq!(r.changes[3].1, 4);
    assert_eq!(r.changes[3].4, Some(459));
    assert_eq!(r.arrays[0].cols, 50);
    assert_eq!(r.output, "9\n");
    assert!(run_profile(
        src,
        "",
        Config {
            steps: 5,
            ..Default::default()
        }
    )
    .is_err());
    assert!(run_profile(
        src,
        "",
        Config {
            timeout: 0,
            ..Default::default()
        }
    )
    .is_err());
    assert!(run_profile(
        src,
        "",
        Config {
            light: true,
            line: 2,
            ..Default::default()
        }
    )
    .is_err());
}
#[test]
fn patterns_and_iterators() {
    let src = r#"fn main(){
 let p=(2,3);
 let x=match p{ (a,b) if a>b=>0,(a,b) if a<b=>a+b,_=>1};
 if let Some(v)=Some(x){println!("{}",v);}
 let z=if let Ok(a)=Err(1){a}else{42};
 let data=[1,2,3,4,5,6];
 let y=data.iter().map(|&x|x*2).filter(|&x|x>2).skip(1).take(2).sum::<i64>();
 println!("{} {}",z,y);
}"#;
    execute(src).unwrap();
    assert_eq!(
        run_profile(src, "", Config::default()).unwrap().output,
        "5\n42 14\n"
    );
    assert!(execute("fn main(){match (1,2){(a,b,c)=>{},_=>{}}}").is_err());
    assert!(execute("fn main(){let a=[1];let x=a.iter().map(|x|1).skip(true).count();}").is_err());
}

#[test]
fn trace_keeps_large_matrices_bounded() {
    let source = r#"fn main(){let mut a=vec![vec![false;1024];8];a[7][1023]=true;println!("{}",a[7][1023]);}"#;
    let trace = execute(source).unwrap();
    assert!(trace.iter().any(|e| matches!(
        e.action,
        algovision_trace::Action::ArrayWrite {
            index: 8191,
            value: Some(1),
            ..
        }
    )));
    assert!(trace
        .iter()
        .any(|e| matches!(&e.action,algovision_trace::Action::Output{text} if text=="true")));
    assert!(execute(&source.replace(";8]", ";9]")).is_err());
    assert!(execute("fn main(){let a=[0;8192]; for i in 0..64 {let x=a.clone();}}").is_err());
}

#[test]
fn cube_and_large_dp() {
    let src = r#"fn main(){
 let mut dp=vec![vec![vec![0;4];3];2];
 dp[1][2][3]+=7;
 println!("{} {} {} {}",dp.len(),dp[1].len(),dp[1][2].len(),dp[1][2][3]);
}"#;
    execute(src).unwrap();
    let cfg = || Config {
        light: true,
        ..Default::default()
    };
    let r = run_profile(src, "", cfg()).unwrap();
    assert_eq!(r.output, "2 3 4 7\n");
    let a = &r.arrays[0];
    assert_eq!((a.plane_rows, a.cols, a.data[23]), (Some(3), 4, 7));
    assert!(execute(&src.replace("[1][2][3]+=", "[0][3][0]+=")).is_err());
    assert!(execute("fn main(){let a=vec![vec![vec![vec![0;1];2];3];4];}").is_err());
    let r = run_profile(
        "fn main(){let mut dp=vec![vec![0;1000];400];dp[399][999]=5;}",
        "",
        cfg(),
    )
    .unwrap();
    assert_eq!(r.arrays[0].data[399999], 5);
    assert!(run_profile("fn main(){let dp=vec![vec![0;1000];2501];}", "", cfg()).is_err());
}

#[test]
fn large_repeats_are_charged_without_snapshot_clones() {
    let src="fn main(){let mut dp=vec![vec![0;1501];1501];dp[1500][1500]=9;println!(\"{}\",dp[1500][1500]);}";
    let r = run_profile(
        src,
        "",
        Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.output, "9\n");
    assert_eq!(r.omitted, 1);
    assert!(run_profile(src, "", Config::default()).is_err());
    assert!(execute(src).unwrap_err().message.contains("8,192"));
    let r = run_profile(
        "fn main(){let a=vec![0;1000001];println!(\"{}\",a.len());}",
        "",
        Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.output, "1000001\n");
    assert!(run_profile(
        "fn main(){let a=vec![0;2500000];let b=vec![0;2500000];}",
        "",
        Config {
            light: true,
            ..Default::default()
        }
    )
    .is_err());
}
