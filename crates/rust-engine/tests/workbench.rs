use algovision_trace::Action;
use rust_engine::execute_with_input;
fn output(src: &str, input: &str) -> Vec<String> {
    execute_with_input(src, input)
        .unwrap_or_else(|e| panic!("{:?}", e.error))
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}
#[test]
fn iterator_pairs() {
    let src = r#"fn main(){
 let a=vec![8,7,3]; let b=vec![4,1];
 for (i,&x) in a.iter().enumerate(){ println!("{} {}",i,x); }
 for (&x,&y) in a.iter().zip(b.iter()){println!("{}",x-y);}
 let c:Vec<i32>=a.iter().zip(&b).map(|(&x,&y)|x+y).collect();
 let d=a.iter().rev().enumerate().map(|(i,&x)|i+x).collect::<Vec<_>>();
 let pairs=a.iter().copied().zip(b.iter().copied()).collect::<Vec<_>>();
 println!("{:?} {:?} {}",c,d,pairs[1].1);
}"#;
    assert_eq!(
        output(src, ""),
        ["0 8", "1 7", "2 3", "4", "6", "[12, 8] [3, 8, 10] 1"]
    );
}
#[test]
fn collected_pairs_keep_tuple_format_and_iteration() {
    let src = r#"fn main(){
      let a=vec![4,9]; let pairs=a.iter().copied().enumerate().collect::<Vec<_>>();
      println!("{:?}",pairs);
      for &(i,v) in &pairs{println!("{} {}",i,v);}
    }"#;
    assert_eq!(output(src, ""), ["[(0, 4), (1, 9)]", "0 4", "1 9"]);
}
#[test]
fn collected_pairs_report_emptiness_by_pair_count() {
    let src = r#"fn main(){
        let a = vec![1];
        let empty: Vec<i32> = vec![];
        let numbered = a.iter().enumerate().collect::<Vec<_>>();
        let none = empty.iter().enumerate().collect::<Vec<_>>();
        let zipped = a.iter().zip(&a).collect::<Vec<_>>();
        let truncated = a.iter().zip(&empty).collect::<Vec<_>>();
        println!("{} {}", numbered.len(), numbered.is_empty());
        println!("{} {}", none.len(), none.is_empty());
        println!("{} {}", zipped.len(), zipped.is_empty());
        println!("{} {}", truncated.len(), truncated.is_empty());
    }"#;
    assert_eq!(output(src, ""), ["1 false", "0 true", "1 false", "0 true"]);
}
#[test]
fn graph_rows() {
    let src = r#"fn main(){
 input!{n:usize}
 let mut g=vec![vec![];n];
 g[2].push(4); g[0].push(1); g[0].push(2);
 for &v in &g[0]{println!("{}",v);}
 for &v in g[2].iter(){println!("{}",v);}
 println!("{:?} {} {}",g,g[0].len(),g[2][0]);
}"#;
    assert_eq!(output(src, "3"), ["1", "2", "4", "[[1, 2], [], [4]] 2 4"]);
    assert!(execute_with_input(src, "2").is_err());
    assert_eq!(
        output(&src.replace("vec![]", "Vec::new()"), "3"),
        output(src, "3")
    );
    let traces = execute_with_input(src, "3").unwrap();
    assert_eq!(
        traces
            .iter()
            .filter_map(|e| e.row_offsets.clone())
            .collect::<Vec<_>>(),
        [vec![0, 0, 0, 1], vec![0, 1, 1, 2], vec![0, 2, 2, 3]]
    );
}
#[test]
fn empty_zip_and_limits() {
    assert_eq!(
        output(
            r#"fn main(){let a=vec![4];let b=vec![];let c=a.iter().zip(&b).map(|(&x,&y)|x+y).collect::<Vec<_>>();println!("{:?}",c);}"#,
            ""
        ),
        ["[]"]
    );
    assert!(execute_with_input(
        "fn main(){let mut g=vec![vec![];1];for i in 0..8193{g[0].push(i);}}",
        ""
    )
    .is_err());
}
