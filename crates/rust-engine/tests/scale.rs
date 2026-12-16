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
    assert!(execute("fn main(){let a=[0;1025];}").is_err());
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
    assert!(run_profile("fn main(){let a=[0;200001];}", "", Config::default()).is_err());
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
