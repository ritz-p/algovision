use algovision_trace::Action;
use rust_engine::{execute, execute_with_input, run_profile};

fn check(src: &str, input: &str, expected: &str) {
    let events = execute_with_input(src, input).unwrap_or_else(|f| panic!("{:?}", f.error));
    let output: String = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(format!("{text}\n")),
            _ => None,
        })
        .collect();
    assert_eq!(output, expected);
    assert_eq!(
        run_profile(src, input, Default::default()).unwrap().output,
        expected
    );
}

#[test]
fn rows_are_not_tuples() {
    check(
        r#"fn main(){
    input!{a:[[usize;2];2],s:[Chars;2]}
    for (i,r) in a.iter().enumerate(){println!("{} {}",i,r.iter().sum::<usize>());}
    for row in s{println!("{}",row.iter().collect::<String>());}
    println!("{}",a[1].iter().join(","));
    let mut g=vec![vec![];2];g[0].push(1);
    for x in &g[0]{println!("{}",*x);}
    for (i,x) in a[0].iter().enumerate(){println!("{} {}",i,*x);}
}"#,
        "1 2 3 4 ab 猫犬",
        "0 3\n1 7\nab\n猫犬\n3,4\n1\n0 1\n1 2\n",
    );
}
#[test]
fn closure_references() {
    check(
        r#"fn main(){
    let v=vec![1,2];let b=vec![true,false];let c=vec!['a','b','a'];
    println!("{} {} {}",v.iter().any(|x|*x==2),b.iter().all(|x|*x),c.iter().filter(|x|**x=='a').count());
    let t=vec![(3,2),(1,2)];
    let a=t.iter().map(|&(x,_)|x).collect::<Vec<_>>();
    println!("{a:?}");
}"#,
        "",
        "true false 2\n[3, 1]\n",
    );
}
#[test]
fn vectors_and_map_endpoints() {
    check(
        r#"use std::collections::BTreeMap;fn main(){
    let mut v=Vec::with_capacity(4);v.push(1);v.push(3);v.insert(1,2);
    let last=v.pop().unwrap();println!("{v:?} {last}");
    let mut p=vec![];p.push((2,1));p.push((1,3));p.push((1,2));p.sort();
    println!("{} {:?}",(p[0].0,p[0].1)==(1,2),p);
    let mut m=BTreeMap::new();m.insert(3,4);m.insert(1,2);m.insert(5,6);
    let (a,b)=m.pop_first().unwrap();println!("{a} {b}");
    while let Some((k,v))=m.pop_last(){println!("{k} {v}");}
    println!("{}",m.pop_first().is_none());
}"#,
        "",
        "[1, 2] 3\ntrue [(1, 2), (1, 3), (2, 1)]\n1 2\n5 6\n3 4\ntrue\n",
    );
    for code in [
        "let mut a=[1];a.insert(0,2);",
        "let mut v=vec![];let n=v.pop().unwrap();",
        "let mut v=vec![2];v.insert(2,0);",
    ] {
        assert!(execute(&format!("fn main(){{{code}}}")).is_err());
    }
}

#[test]
fn typed_find_pop_and_single_field_tuple() {
    check(
        r#"fn main(){
        let c=vec!['a','猫']; let x=c.into_iter().find(|&x|x=='猫');println!("{x:?} {}",x.unwrap());
        let mut b=vec![true,false];let y=b.iter().find(|&&x|x);println!("{}",*y.unwrap());
        println!("{} {}",b.pop().unwrap(),b.pop().unwrap());
        let t=vec![(3,), (1,)];let v=t.iter().map(|p|p.0).collect::<Vec<_>>();println!("{v:?}");
    }"#,
        "",
        "Some('猫') 猫\ntrue\nfalse true\n[3, 1]\n",
    );
}
#[test]
fn row_adapters_keep_their_order() {
    check(
        r#"fn main(){
 let a=[['a','b','c']];println!("{}",a[0].iter().skip(1).take(1).collect::<String>());
 input!{g:[Chars;2]}
 println!("{}",g[1].iter().rev().step_by(2).take(2).collect::<String>());
}"#,
        "ab 猫犬鳥海",
        "b\n海犬\n",
    );
}

#[test]
fn tuple_map_preserves_the_borrowing_mode() {
    check(
        r#"fn main(){
    let t=vec![(3,2)];
    let a=t.iter().map(|p|if *p==(3,2){1}else{0}).collect::<Vec<_>>();
    let b=t.iter().map(|(x,y)|*x+*y).sum::<usize>();
    let c=t.into_iter().map(|p|p.0).sum::<usize>();
    println!("{a:?} {b} {c}");
}"#,
        "",
        "[1] 5 3\n",
    );
}
#[test]
fn mixed_tuple_expressions_and_boolean_join() {
    check(
        r#"fn pair()->(usize,usize){(5,6)}
fn main(){
    let p=(1,2);let t=vec![p,(3,4),pair()];
    let a=[[true,false]];
    println!("{} {} {} {}",t[0].0,t[1].1,t[2].0,a[0].iter().join(","));
}"#,
        "",
        "1 4 5 true,false\n",
    );
}
#[test]
fn insert_establishes_the_element_type() {
    check(
        r#"fn main(){
    let mut v=Vec::with_capacity(2);v.insert(0,'a');v.insert(0,'猫');
    let mut b=vec![];b.insert(0,true);b.insert(1,false);
    println!("{} {} {} {}",v[0],v[1],b[0],b[1]);
}"#,
        "",
        "猫 a true false\n",
    );
    assert!(execute("fn main(){let mut v=vec![];v.insert(0,'x');v.insert(0,1);}").is_err());
}

#[test]
fn adapted_character_rows_use_cell_indices() {
    check(
        r#"fn main(){
        let a=[['a','b'],['猫','犬']];
        for x in a[0].iter().rev(){println!("{}",*x);}
        for (i,x) in a[1].iter().copied().skip(1).enumerate(){println!("{i} {x}");}
        input!{s:[Chars;2]}
        for x in s[1].iter().rev().take(2){println!("{}",*x);}
    }"#,
        "x abc",
        "b\na\n0 犬\nc\nb\n",
    );
}
#[test]
fn tuple_literal_pop_preserves_width_and_order() {
    check(
        r#"fn main(){
        let mut v=vec![(1,2),(3,4)];
        let p=v.pop().unwrap();println!("{p:?} {v:?}");
        if let Some((a,b))=v.pop(){println!("{a} {b}");}
        println!("{} {:?}",v.len(),v.pop().unwrap_or_default());
        v.push((5,6));println!("{:?}",v.pop().unwrap());
        let mut t=vec![(7,8,9)];let item=t.pop();println!("{:?}",item.unwrap());
    }"#,
        "",
        "(3, 4) [(1, 2)]\n1 2\n0 (0, 0)\n(5, 6)\n(7, 8, 9)\n",
    );
    assert!(execute("fn main(){let mut a=[(1,2)];a.pop();}").is_err());
}
#[test]
fn typed_filter_map_converts_chars_and_row_cells() {
    check(
        r#"fn main(){
        let c=vec!['1','x'];
        let v=c.iter().filter_map(|c|c.to_digit(10)).collect::<Vec<_>>();
        let a=[['2','0'],['x','7']];
        let sum=a[1].iter().filter_map(|c|c.to_digit(10)).sum::<u32>();
        println!("{v:?} {sum}");
    }"#,
        "",
        "[1] 7\n",
    );
}

#[test]
fn character_row_slices_are_relative_to_the_row_before_adapters() {
    check(
        r#"fn main(){
        let a=[['a','b','c'],['x','猫','犬']];
        println!("{}",a[0][1..2].iter().any(|c| *c=='a'));
        for c in a[1][1..=2].iter().rev(){println!("{}",*c);}
        input!{s:[Chars;2]}
        for c in s[1][1..].iter().skip(1){println!("{}",*c);}
        println!("{}",s[1][2..2].iter().any(|_| true));
    }"#,
        "a wxyz",
        "false\n犬\n猫\ny\nz\nfalse\n",
    );
    for range in ["1..3", "2..1", "3..", "..=2"] {
        let src = format!(
            "fn main(){{let a=[['a','b'],['c','d']];let x=a[0][{range}].iter().any(|c| *c=='a');}}"
        );
        assert!(execute(&src)
            .unwrap_err()
            .message
            .contains("スライスの範囲外"));
    }
}

#[test]
fn option_closures_preserve_the_reference_from_find() {
    check(
        r#"fn main(){
        let v=vec!['a','猫'];
        let n=v.iter().find(|c| **c=='猫').map(|c| (*c).to_string().len()).unwrap();
        println!("{n}");
    }"#,
        "",
        "3\n",
    );
}

#[test]
fn skipped_map_can_return_a_character_from_find() {
    check(
        r#"fn main(){
        let v=vec!['a'];
        let x=v.iter().find(|p|**p=='b').map(|p|*p).unwrap_or('?');
        let y=v.iter().find(|p|**p=='b').map(|&c|c).unwrap_or('猫');
        println!("{x} {y}");
    }"#,
        "",
        "? 猫\n",
    );
}

#[test]
fn cloned_character_lookup_keeps_the_borrowed_payload() {
    check(
        r#"fn main(){
        let v=vec!['猫'];let found=v.iter().find(|p|**p=='猫');
        let copied=found.clone();let ch=copied.unwrap();
        println!("{} {}",*ch,found.is_some());
    }"#,
        "",
        "猫 true\n",
    );
}

#[test]
fn borrowed_characters_match_literal_payloads() {
    check(
        r#"fn main(){
        let v=vec!['猫'];let found=v.iter().find(|p|**p=='猫');
        let a=match found{Some(&'猫')=>1,_=>0};
        let b=match found{Some('猫')=>2,_=>0};
        println!("{a} {b}");
    }"#,
        "",
        "1 2\n",
    );
}

#[test]
fn row_values_use_the_element_width() {
    check(
        r#"fn main(){
let mut rows=vec![vec![0u32]];
rows[0].insert(0,!0);
println!("{}",rows[0][0]);
println!("{}",rows[0].contains(&!0));
let mut a:Vec<Vec<u8>>=vec![vec![];2];
a[1].insert(0,!0);
println!("{}",a[1][0]);
}"#,
        "",
        "4294967295\ntrue\n255\n",
    );
}

#[test]
fn appended_rows_keep_unsigned_width() {
    check(
        r#"fn main(){let mut rows=vec![];rows.push(vec![0u32]);rows.push(vec![!0]);println!("{}",rows[1][0]);}"#,
        "",
        "4294967295\n",
    );
}
#[test]
fn emptiness_uses_only_row_bounds() {
    let events =
        execute("fn main(){let rows=vec![vec![0;8192]];for _ in 0..100{if rows[0].is_empty(){}}}")
            .unwrap();
    assert!(!events
        .iter()
        .any(|e| matches!(e.action, Action::ArrayRead { .. })));
    check(
        r#"fn main(){let mut rows=vec![vec![];2];rows[1].push(3);println!("{} {}",rows[0].is_empty(),rows[1].is_empty());}"#,
        "",
        "true false\n",
    );
    assert!(execute("fn main(){let rows=vec![vec![2]];let b=rows[1].is_empty();}").is_err());
}
