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
fn dfs_and_mutable_rows() {
    check(
        r#"fn edge(g:&mut Vec<Vec<usize>>){g[0].push(1); g[1].push(2);let g=0;}
fn dfs(g:&Vec<Vec<usize>>,u:usize,seen:&mut Vec<bool>){
    seen[u]=true;
    for v in &g[u]{if !seen[*v]{dfs(g,*v,seen);}}
}
fn main(){
    let mut g=vec![vec![];4];edge(&mut g);g[2].push(0);
    let mut seen=vec![false;4];dfs(&g,0,&mut seen);
    println!("{:?} {}",seen,g[1][0]);
}"#,
        "",
        "[true, true, true, false] 2\n",
    );
}
#[test]
fn char_and_bool_slices() {
    check(
        r#"fn edit(mut v:Vec<char>)->Vec<char>{v.push('猫');v}
fn append(b:&mut Vec<bool>){b.push(true);b.swap(0,1);}
fn both(v:&[char],b:&[bool]){println!("{} {}",v[0],b[0]);}
fn main(){let c=vec!['a'];let x=edit(c);let mut b=vec![false];append(&mut b);both(&x[1..],&b);}"#,
        "",
        "猫 true\n",
    );
}
#[test]
fn matrices() {
    check(
        r#"fn grid(a:Vec<Vec<char>>)->Vec<Vec<char>>{a}
fn sum(a:&[Vec<usize>])->usize{a[0][0]+a[1][1]}
fn main(){input!{s:[Chars;2], a:[[usize;2];2]}let t=grid(s);println!("{} {}",t[1][1],sum(&a));}"#,
        "ab 猫犬 1 2 3 4",
        "犬 5\n",
    );
}
#[test]
fn scalars() {
    check(
        r#"fn size(s:&str)->usize{s.len()}
fn square(x:f64)->f64{x*x}
fn wide(x:u128)->i128{x as i128+1}
fn main(){let s=String::from("xyz");
println!("{} {} {} {} {}",size(&s),size("猫"),size(&s[1..]),square(1.5),wide(99u128));}"#,
        "",
        "3 3 2 2.25 100\n",
    );
}
#[test]
fn nested_calls() {
    check(
        r#"use std::collections::{HashMap,HashSet,VecDeque};
fn add(m:&mut HashMap<usize,Vec<usize>>){m.entry(4).or_insert(vec![]).push(8);}
fn len(m:&HashMap<usize,Vec<usize>>)->usize{m[&4].len()}
fn visit(s:&HashSet<(usize,usize)>)->bool{s.contains(&(1,2))}
fn queue(q:&mut VecDeque<(String,usize)>){q.push_back((String::from("q"),4));}
fn main(){
    let mut m=HashMap::new();add(&mut m);
    let mut s=HashSet::new();s.insert((1,2));
    let mut q=VecDeque::new();queue(&mut q);
    let (x,i)=q.pop_front().unwrap();println!("{} {} {x} {i}",len(&m),visit(&s));
}"#,
        "",
        "1 true q 4\n",
    );
}
#[test]
fn signatures_reject_incompatible_shapes() {
    for code in [
"fn f(x:Vec<bool>){}fn main(){f(vec!['a']);}",
"fn f(x:&Vec<Vec<usize>>){}fn main(){let a=vec![1];f(&a);}",
"fn f(x:u128){}fn main(){f(-1);}",
"fn f()->Vec<char>{vec![42]}fn main(){let x=f();}",
"use std::collections::HashMap; fn f(m:&HashMap<char,char>){}fn main(){let mut m=HashMap::new();m.insert('a',1);f(&m);}",
]{assert!(execute(code).is_err(),"{code}");}
}

#[test]
fn empty_rows_use_the_signature() {
    check(
        r#"fn empty()->Vec<Vec<usize>>{vec![]}
fn chars()->Vec<Vec<char>>{Vec::new()}
fn flags(x:&[Vec<bool>])->usize{x.len()}
fn edges(g:Vec<Vec<(usize,usize)>>)->usize{g.len()}
fn main(){
    let v=Vec::new();let c=chars();
    println!("{} {} {} {}",empty().len(),c.len(),flags(&v),edges(vec![]));
}"#,
        "",
        "0 0 0 0\n",
    );
}

#[test]
fn empty_weighted_graph_keeps_every_vertex() {
    check(
        r#"fn edges(g:Vec<Vec<(usize,usize)>>)->usize{g.len()}
fn make(n:usize)->Vec<Vec<(usize,usize)>>{vec![Vec::new();n]}
fn first_edge(g:&mut Vec<Vec<(usize,usize)>>){g[1].push((2,7));}
fn main(){
    println!("{} {}",edges(vec![vec![];4]),make(3).len());
    let mut g=vec![vec![];3];first_edge(&mut g);
    println!("{g:?}");
}"#,
        "",
        "4 3\n[[], [(2, 7)], []]\n",
    );
    assert!(execute("fn edges(g:Vec<Vec<(usize,usize)>>){} fn main(){let mut g=vec![vec![];3];g[0].push(1);edges(g);}").is_err());
}

#[test]
fn typed_child_vectors_preserve_their_elements() {
    check(
        r#"use std::collections::HashMap;
fn chars(m:HashMap<char,Vec<char>>)->HashMap<char,Vec<char>>{m}
fn flags(m:&HashMap<char,Vec<bool>>)->bool{m[&'x'][1]}
fn main(){
    let mut m=HashMap::new();
    m.insert('x',vec!['猫']);m.insert('y',vec![]);
    let c=chars(m);
    let mut b=HashMap::new();
    let v=vec![false,true];
    b.insert('x',v);
    println!("{} {} {}",c.len(),c[&'x'][0],flags(&b));
}"#,
        "",
        "2 猫 true\n",
    );
}

#[test]
fn child_vector_mismatches_are_rejected() {
    for (ty, value) in [
        ("char", "true"),
        ("bool", "'a'"),
        ("bool", "1"),
        ("char", "97"),
        ("usize", "'a'"),
    ] {
        let src=format!("use std::collections::HashMap;fn f(m:HashMap<char,Vec<{ty}>>){{}}fn main(){{let mut m=HashMap::new();m.insert('x',vec![{value}]);f(m);}}");
        assert!(
            execute(&src)
                .unwrap_err()
                .message
                .contains("関数で指定した型"),
            "{src}"
        );
    }
}

#[test]
fn empty_char_and_bool_grids_keep_offsets_and_element_types() {
    check(
        r#"fn chars(g:Vec<Vec<char>>)->usize{g.len()}
fn flags(g:Vec<Vec<bool>>)->usize{g.len()}
fn make()->Vec<Vec<char>>{vec![vec![];3]}
fn mark(g:&mut Vec<Vec<bool>>){g[1].push(false);g[1][0]=true;}
fn main(){
    println!("{} {}",chars(vec![vec![];2]),flags(vec![vec![];2]));
    let mut c=make();c[2].push('猫');println!("{} {} {}",c.len(),c[1].len(),c[2][0]);
    let mut b=vec![vec![];3];mark(&mut b);
    println!("{} {} {b:?}",b.len(),b[1][0]);
    for x in b[1].iter().rev(){println!("{}",*x);}
}"#,
        "",
        "2 2\n3 0 猫\n3 true [[], [true], []]\ntrue\n",
    );
    assert!(execute(
        "fn f(g:Vec<Vec<char>>){}fn main(){let mut g=vec![vec![];2];g[1].push(1);f(g);}"
    )
    .is_err());
    assert!(execute(
        "fn f(g:Vec<Vec<bool>>){}fn main(){let mut g=vec![vec![];2];g[1].push('x');f(g);}"
    )
    .is_err());
}

#[test]
fn vectors_extracted_from_maps_cross_function_boundaries() {
    check(
        r#"use std::collections::HashMap;
fn chars()->Vec<char>{let mut m=HashMap::new();m.insert('x',vec!['猫']);m[&'x'].clone()}
fn first(v:Vec<char>)->char{v[0]}
fn flags(m:&HashMap<char,Vec<bool>>)->Vec<bool>{m[&'x'].clone()}
fn invert(mut v:Vec<bool>)->Vec<bool>{v[0]=!v[0];v}
fn main(){
    let mut m=HashMap::new();m.insert('x',vec![true]);
    let b=invert(m[&'x'].clone());let orig=flags(&m);
    let mut c=HashMap::new();c.insert('y',vec!['a']);
    println!("{} {} {} {}",first(chars()),first(c[&'y'].clone()),b[0],orig[0]);
}"#,
        "",
        "猫 a false true\n",
    );
    assert!(execute("use std::collections::HashMap;fn f()->Vec<char>{let mut m=HashMap::new();m.insert('x',vec![true]);m[&'x'].clone()}fn main(){let a=f();}").is_err());
}

#[test]
fn extracted_vectors_compare_to_typed_arrays_in_either_order() {
    check(
        r#"use std::collections::HashMap;
fn main(){
    let b=vec![true,false];let mut m=HashMap::new();m.insert('x',b.clone());
    let v=vec!['猫','a'];let mut c=HashMap::new();c.insert('y',v.clone());
    let other=vec!['a','猫'];
    println!("{} {} {} {}",m[&'x']==b,b!=m[&'x'],v==c[&'y'],c[&'y']!=other);
}"#,
        "",
        "true false true true\n",
    );
    assert!(execute("use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert('a',vec![true]);let v=vec![1];let ok=m[&'a']==v;}").is_err());
}

#[test]
fn pass_shared_chars_selected_in_a_branch() {
    check(
        r#"fn first(v:&[char])->char{v[0]}
fn main(){let v=vec!['a','猫'];let p=if true{&v[1..]}else{&v[..]};println!("{}",first(p));}"#,
        "",
        "猫\n",
    );
}
