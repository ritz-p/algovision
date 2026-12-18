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
fn typed_input_and_loop_bindings() {
    check(
        r#"use proconio::input;fn main(){
    input!{a:[(String,usize);2],b:[(usize,char);1],p:[(f64,f64);1],chars:[char;2]}
    let (text,x)=a[1];println!("{} {} {}",a[0].0,text,x);
    for (i,(name,n)) in a.iter().enumerate(){println!("{} {} {}",i,name,*n);}
    for (n,ch) in b{println!("{n} {ch}");}
    println!("{} {}",p[0].0+p[0].1,chars[1]);
}"#,
        "猫 3 fox 4 5 a 2.5 3.0 b c",
        "猫 fox 4\n0 猫 3\n1 fox 4\n5 a\n5.5 c\n",
    );
}
#[test]
fn map_set_and_optional_items() {
    check(
        r#"use std::collections::{HashSet,HashMap};fn main(){
    let mut s=HashSet::new();s.insert((2,3));s.insert((2,3));
    println!("{} {}",s.len(),s.contains(&(2,3)));
    for &(x,y) in &s{println!("{x} {y}");}
    let mut m=HashMap::new();m.insert('a','猫');
    println!("{} {}",m[&'a'],*m.get(&'a').unwrap());
    let mut counts=HashMap::new();
    for c in "abba".chars(){*counts.entry(c).or_insert(0)+=1;}
    println!("{} {}",counts[&'a'],counts[&'b']);
    let mut groups=HashMap::new();
    groups.entry(4).or_insert(vec![]).push(3);
    groups.entry(4).or_insert(vec![]).push(8);
    println!("{:?} {}",groups[&4],groups[&4].len());
    let mut g=vec![HashSet::<usize>::new();2];
    g[0].insert(7);println!("{} {}",g[0].contains(&7),g[1].len());
    let mut v:Vec<Option<usize>>=vec![None;2];v[0]=Some(9);
    println!("{} {}",v[0].unwrap(),v[1].is_none());
}"#,
        "",
        "1 true\n2 3\n猫 猫\n2 2\n[3, 8] 2\ntrue 0\n9 true\n",
    );
}
#[test]
fn mixed_queues_and_strings() {
    check(
        r#"use std::collections::VecDeque;fn main(){
    let mut q:VecDeque<(String,usize)>=VecDeque::new();
    q.push_back((String::from("a"),1));
    q.push_front((String::from("b"),2));
    let mut v:Vec<String>=vec![];
    while let Some((x,i))=q.pop_front(){v.push(x);println!("{i}");}
    println!("{:?} {}",v,v[0]);
    q.push_back((String::from("c"),3));
    let (x,i)=q.pop_back().unwrap();println!("{x} {i}");
    q.push_back((String::from("d"),4));
    if let Some((z,n))=q.pop_front(){println!("{z} {n}");}
}"#,
        "",
        "2\n1\n[\"b\", \"a\"] b\nc 3\nd 4\n",
    );
    for src in [
        "let mut v=vec![None;2];v[1]=2;",
        "let mut q=VecDeque::new();q.push_back(('a',1));q.push_back(('b','c'));",
        "let mut s=HashSet::new();s.insert((1,2));s.insert(3);",
    ] {
        assert!(
            execute(&format!(
                "use std::collections::{{VecDeque,HashSet}};fn main(){{{src}}}"
            ))
            .is_err(),
            "{src}"
        );
    }
}

#[test]
fn constructors_and_nested_indexing() {
    check(
        r#"use std::{iter::FromIterator,collections::{HashMap,HashSet}};
fn main(){
    input!{s:Chars,t:[String;2]}
    let set=HashSet::from_iter(s.iter().cloned());
    let words=HashSet::from_iter(t);
    println!("{} {}",set.contains(&'猫'),words.len());
    let mut m=HashMap::new();
    m.entry(4).or_insert(vec![]).push(8);
    let a=vec![("猫",5),("犬",6)];
    let b=vec![Some(2),None];
    println!("{} {} {} {}",m[&4][0],a[1].0,a[1].1,b[0].unwrap());
}"#,
        "猫猫 hello hello",
        "true 1\n8 犬 6 2\n",
    );
}

#[test]
fn queries_before_the_first_insert_and_typed_closures() {
    check(
        r#"use std::collections::{HashSet,HashMap};
fn main(){
    input!{v:[(char,usize);2],pairs:[(String,String);2]}
    println!("{} {}",v.iter().any(|(_,n)|*n>1),v.iter().map(|(_,n)|n).sum::<usize>());
    let mut set=HashSet::new();
    for (a,b) in &pairs{if !set.contains(&(a,b)){set.insert((a,b));}}
    let mut m=HashMap::new();if !m.contains_key(&'x'){m.insert('x','猫');}
    println!("{} {}",set.len(),m[&'x']);
}"#,
        "a 1 b 3 x y x y",
        "true 4\n1 猫\n",
    );
}

#[test]
fn filters_preserve_mixed_items() {
    check(
        r#"fn main(){
    let v=vec![("a",1),("b",2)];
    let sum=v.iter().filter(|_|true).filter(|(_,n)|*n>0).map(|(_,n)|*n).sum::<usize>();
    println!("{sum}");
}"#,
        "",
        "3\n",
    );
}
#[test]
fn map_overwrite_lookup_and_unordered_equality() {
    check(
        r#"use std::collections::{HashMap,HashSet};fn main(){
    let mut m=HashMap::new();m.insert('a',1);
    let old=m.insert('a',2).unwrap();println!("{old}");
    match m.get(&'a'){Some(n)=>println!("{}",*n),None=>{}}
    m.insert('b',4);
    let mut n=HashMap::new();n.insert('b',4);n.insert('a',2);
    let mut a=HashSet::new();a.insert((1,2));a.insert((3,4));
    let mut b=HashSet::new();b.insert((3,4));b.insert((1,2));
    println!("{} {}",a==b,m==n);
    n.insert('b',2);println!("{}",m!=n);
}"#,
        "",
        "1\n2\ntrue true\ntrue\n",
    );
}

#[test]
fn composite_option_checks_patterns_before_binding() {
    check(
        r#"use std::collections::{HashMap,VecDeque};
fn main(){
    let mut m=HashMap::new();m.insert('a',1);
    match m.get(&'a'){Some(&2)=>println!("bad"),Some(&1)=>println!("borrowed"),_=>{}}
    match m.remove(&'a'){Some(2)=>println!("bad"),Some(1)=>println!("hit"),_=>{}}
    m.insert('a',5);
    match m.remove(&'a'){Some(1..=3)=>println!("bad"),_=>println!("miss")}
    let mut q=VecDeque::new();q.push_back(('猫',2));
    match q.pop_front(){Some((x,3))=>println!("{x}"),Some(('猫',n))=>println!("{n}"),_=>{}}
}"#,
        "",
        "borrowed\nhit\nmiss\n2\n",
    );
}
#[test]
fn missing_composite_entries_use_typed_defaults() {
    check(
        r#"use std::collections::{HashMap,VecDeque};
fn main(){
    let mut m=HashMap::new();m.insert('a','b');
    let missing=m.remove(&'z');
    println!("{} {} {}",missing.unwrap_or('x'),m.remove(&'z').unwrap_or('y'),m.remove(&'a').unwrap_or('z'));
    let mut words=HashMap::new();words.insert(1,String::from("word"));
    println!("{}",words.remove(&2).unwrap_or(String::from("empty")));
    let mut q=VecDeque::new();q.push_back(('a',1));q.pop_front();
    let (ch,n)=q.pop_front().unwrap_or(('b',2));println!("{ch} {n}");
}"#,
        "",
        "x y b\nempty\nb 2\n",
    );
}
#[test]
fn composite_option_equality_in_both_orders() {
    check(
        r#"use std::collections::HashMap;
fn main(){
    let mut m=HashMap::new();m.insert('a',1);
    println!("{}",Some(1)==m.insert('a',2));
    let old=m.remove(&'a');
    println!("{} {} {} {}",old==Some(2),Some(3)!=old,old!=None,None==m.remove(&'a'));
    let mut c=HashMap::new();c.insert(1,'x');println!("{}",c.remove(&1)==Some('x'));
}"#,
        "",
        "true\ntrue true true true\ntrue\n",
    );
}

#[test]
fn composite_predicates_borrow_the_iterator_item() {
    check(
        r#"fn main(){
        let v=vec![1.0,2.0,3.0];
        let a=v.iter().filter(|x| **x>1.0).map(|_|1).sum::<usize>();
        let b=v.iter().skip_while(|x| **x<2.0).take_while(|&x| *x<3.0).map(|_|1).sum::<usize>();
        let c=v.into_iter().filter(|x| *x>2.0).map(|_|1).sum::<usize>();
        println!("{a} {b} {c}");
    }"#,
        "",
        "2 1 1\n",
    );
}

#[test]
fn integer_sets_compare_across_storage_formats() {
    check(
        r#"use std::collections::HashSet;fn main(){
        let mut g=vec![HashSet::<usize>::new();1];
        let mut s=HashSet::new();
        println!("{}",g[0]==s);
        g[0].insert(7);g[0].insert(3);
        s.insert(3);s.insert(7);
        println!("{} {}",g[0]==s,s==g[0]);
        s.insert(9);
        println!("{}",g[0]!=s);
    }"#,
        "",
        "true\ntrue true\ntrue\n",
    );
}

#[test]
fn count_does_not_require_a_numeric_conversion() {
    check(
        r#"fn main(){
        let v=vec![("a",1),("b",2)];
        let n=v.iter().filter(|(_, n)| *n>1).count();
        let k=v.iter().take_while(|(_, n)| *n<3).count();
        println!("{n} {k}");
    }"#,
        "",
        "1 2\n",
    );
    assert!(
        execute("fn main(){let v=vec![1.0];let x=v.iter().filter(|_|true).sum::<usize>();}")
            .is_err()
    );
}

#[test]
fn borrowed_composite_loop_items_can_be_dereferenced() {
    check(
        r#"fn main(){
        let v=vec![('a',1),('猫',2)];
        for p in &v{let (ch,n)=*p;println!("{ch} {n}");}
        for (i,p) in v.iter().enumerate(){let (ch,n)=*p;println!("{i} {ch} {n}");}
    }"#,
        "",
        "a 1\n猫 2\n0 a 1\n1 猫 2\n",
    );
    assert!(execute("fn main(){let v=vec![('a',1)];for p in v{let (c,n)=*p;}}").is_err());
}

#[test]
fn comparison_budget_includes_both_nested_payloads() {
    // With the escaped-text allowance one side fits in the budget, but both exceed it.
    let src = format!(
        r#"fn main(){{let v=vec![("{}",1)];for i in 0..500{{let b=v==v;}}}}"#,
        "x".repeat(1000)
    );
    assert!(execute(&src)
        .unwrap_err()
        .message
        .contains("メモリ使用量の上限"));
}

#[test]
fn tuple_locals_preserve_map_lookup_borrows() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();m.insert('a',('x',1));
        let (ch,n)=m.get(&'a').unwrap();println!("{} {}",*ch,*n);
        let pair=m.get(&'a').unwrap();let (c,i)=pair;println!("{} {}",*c,*i);
        let (a,b)=*pair;println!("{a} {b}");
    }"#,
        "",
        "x 1\nx 1\nx 1\n",
    );
}
#[test]
fn promoted_collections_accept_compatible_replacement_snapshots() {
    let src = r#"use std::collections::HashMap;fn main(){
        let mut v=vec![];v.push(String::from("a"));
        v=vec![String::from("b"),String::from("c")];println!("{} {}",v[0],v.len());
        v=vec![];v.push(String::from("z"));println!("{}",v[0]);
        let mut m=HashMap::new();m.insert('x',1);m=HashMap::new();println!("{}",m.len());
    }"#;
    check(src, "", "b 2\nz\n0\n");
    assert!(execute(src).unwrap().iter().any(|e|matches!(&e.action,Action::VariableChanged{name,value:algovision_trace::Value::Composite(c)} if name=="v" && c.items.len()==2)));
    for rhs in ["vec![1.0]", "vec![1]", "vec![('x',1)]", "HashMap::new()"] {
        let src=format!("use std::collections::HashMap;fn main(){{let mut v=vec![];v.push(String::from(\"a\"));v={rhs};}}");
        assert!(execute(&src).is_err(), "{src}");
    }
}

#[test]
fn while_let_borrows_map_lookups_and_owns_removals() {
    check(
        r#"use std::collections::{HashMap,VecDeque};fn main(){
        let mut m=HashMap::new();m.insert('a',1);
        while let Some(n)=m.get(&'a'){println!("{}",*n);break;}
        while let Some(n)=m.remove(&'a'){println!("{n}");}
        while let Some(n)=m.get(&'a'){println!("unexpected");break;}
        let mut t=HashMap::new();t.insert('x',('猫',2));
        while let Some((ch,n))=t.get(&'x'){println!("{} {}",*ch,*n);break;}
        let mut q=VecDeque::new();q.push_back(('a',3));
        while let Some((ch,n))=q.pop_front(){println!("{ch} {n}");}
    }"#,
        "",
        "1\n1\n猫 2\na 3\n",
    );
    assert!(execute("use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert('a',1);while let Some(x)=m.remove(&'a'){let y=*x;}}").is_err());
}

#[test]
fn integer_map_options_can_be_reassigned_in_both_directions() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();m.insert('a',1);
        let mut old=m.remove(&'a');old=None;
        println!("{} {}",old.is_none(),old.unwrap_or(7));
        old=Some(2);println!("{}",old.unwrap());
        old=m.insert('a',3);println!("{}",old.is_none());
        old=m.insert('a',4);println!("{}",old.unwrap());
        let mut other=Some(5);other=m.remove(&'a');println!("{}",other.unwrap());
        let mut missing=m.remove(&'z');missing=Some(6);println!("{}",missing.unwrap());
        let mut chars=HashMap::new();chars.insert(1,'a');
        let mut ch=chars.remove(&1);ch=None;println!("{}",ch.unwrap_or('z'));
        ch=Some('b');println!("{}",ch.unwrap());
    }"#,
        "",
        "true 7\n2\ntrue\n3\n4\n6\nz\nb\n",
    );
    assert!(execute("use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert('a',1);let mut x=m.remove(&'a');x=None;x=Some('b');}").is_err());
}

#[test]
fn cloned_map_lookups_keep_borrowed_payloads() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();m.insert('a',1);
        let found=m.get(&'a');let copied=found.clone();let n=copied.unwrap();
        let absent=m.get(&'b');let other=absent.clone();let k=other.unwrap_or(&7);
        let again=found.clone().unwrap();
        println!("{} {} {} {}",*n,*k,found.is_some(),*again);
    }"#,
        "",
        "1 7 true 1\n",
    );
}

#[test]
fn mixed_queue_iterator_maps_borrowed_tuple_fields_in_order() {
    check(
        r#"use std::collections::VecDeque;fn main(){
        let mut q=VecDeque::new();q.push_back(('a',1));q.push_front(('b',2));
        let total=q.iter().map(|(_,n)| *n).sum::<usize>();
        let values=q.iter().map(|(_,n)| *n).collect::<Vec<usize>>();
        println!("{} {} {} {}",total,values[0],values[1],q.len());
    }"#,
        "",
        "3 2 1 2\n",
    );
}

#[test]
fn first_composite_map_insertion_returns_a_typed_empty_option() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();let mut old=m.insert('a',1);
        println!("{} {}",old.is_none(),m.len());
        old=m.insert('a',2);println!("{} {}",old.unwrap(),m.len());
        let mut chars=HashMap::new();let first=chars.insert(1,'猫');
        println!("{} {}",first.unwrap_or('?'),chars.insert(1,'b').unwrap());
    }"#,
        "",
        "true 1\n1 1\n? 猫\n",
    );
}

#[test]
fn integer_tuples_from_collections_compare_with_ordinary_tuples() {
    check(
        r#"use std::collections::HashSet;fn main(){
        let mut s=HashSet::new();s.insert((1,2));
        let expected=(1,2);
        for p in s{
            println!("{} {} {} {}",p==(1,2),expected==p,p!=(2,1),(1,2)!=p);
        }
        println!("{} {}",expected==(1,2),expected<(2,1));
    }"#,
        "",
        "true true true false\ntrue true\n",
    );
    assert!(execute("use std::collections::HashSet;fn main(){let mut s=HashSet::new();s.insert((1,2));for p in s{let wrong=p==vec![1,2];}}").is_err());
}

#[test]
fn missing_composite_options_retain_their_payload_defaults() {
    check(
        r#"use std::collections::{HashMap,VecDeque};fn main(){
        let mut m=HashMap::new();let first=m.insert(1,String::from("x"));
        println!("{:?} {:?}",first.unwrap_or_default(),m.remove(&2).unwrap_or_default());
        let absent=m.remove(&3);println!("{:?}",absent.unwrap_or_default());
        println!("{} {:?}",m.remove(&1).unwrap_or_default(),m.remove(&2).unwrap_or_default());
        let mut flags=HashMap::new();flags.insert('a',true);
        println!("{}",flags.remove(&'x').unwrap_or_default());
        let mut q=VecDeque::new();q.push_back(('a',1));q.pop_front();
        let p=q.pop_front().unwrap_or_default();println!("{} {}",p.0 as u32,p.1);
    }"#,
        "",
        "\"\" \"\"\n\"\"\nx \"\"\nfalse\n0 0\n",
    );
}

#[test]
fn composite_tuple_fields_evaluate_the_base_once() {
    check(
        r#"use std::collections::{VecDeque,HashMap};fn main(){
        let mut q=VecDeque::new();q.push_back(('a',1));q.push_back(('b',2));
        println!("{} {}",q.pop_front().unwrap().1,q.len());
        println!("{}",q.pop_back().unwrap().0);
        let mut m=HashMap::new();m.insert(1,('猫',true));
        println!("{} {}",m.get(&1).unwrap().0,m.remove(&1).unwrap().1);
    }"#,
        "",
        "1 1\nb\n猫 true\n",
    );
    assert!(execute("use std::collections::VecDeque;fn main(){let mut q=VecDeque::new();q.push_back(('a',1));let x=q.pop_front().unwrap().2;}").is_err());
}

#[test]
fn boolean_tuple_queues_accept_both_annotation_forms() {
    check(
        r#"use std::collections::VecDeque;fn main(){
        let mut q:VecDeque<(usize,bool)>=VecDeque::new();q.push_back((1,false));
        let mut r=VecDeque::<(bool,usize)>::new();r.push_front((true,2));
        let (n,b)=q.pop_front().unwrap();let (a,k)=r.pop_back().unwrap();
        println!("{n} {b} {a} {k}");
    }"#,
        "",
        "1 false true 2\n",
    );
}

#[test]
fn defaults_survive_cloning_and_reassignment_after_the_last_removal() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();m.insert(1,String::from("x"));
        let mut old=m.remove(&1);old=None;
        let mut empty=m.clone();let missing=empty.remove(&1);let copied=missing.clone();
        println!("{:?} {:?}",old.unwrap_or_default(),copied.unwrap_or_default());
        empty.insert(2,String::from("y"));println!("{}",empty.remove(&2).unwrap_or_default());
    }"#,
        "",
        "\"\" \"\"\ny\n",
    );
}

#[test]
fn integer_tuple_ordering_is_lexicographic_in_both_representations() {
    check(
        r#"use std::collections::HashSet;fn main(){
        let mut s=HashSet::new();s.insert((1,2));s.insert((1,3));
        for p in s {
            println!("{} {} {} {}",p<(2,0),(1,2)<=p,p>=(1,2),(0,9)<p);
        }
    }"#,
        "",
        "true true true true\ntrue true true true\n",
    );
    assert!(execute("use std::collections::HashSet;fn main(){let mut a=HashSet::new();a.insert((1,2));let b=a<a;}").is_err());
    assert!(execute("use std::collections::HashMap;fn main(){let mut a=HashMap::new();a.insert('x',1);let b=a>=a;}").is_err());
}
#[test]
fn chained_unwrap_consumes_a_nested_option_only_once() {
    check(
        r#"fn main(){
        let mut chars=vec![Some('猫')];println!("{}",chars.pop().unwrap().unwrap());
        let mut v=vec![Some(3),Some(7)];
        println!("{} {}",v.pop().unwrap().unwrap(),v.len());
        println!("{}",v.pop().unwrap().unwrap());
    }"#,
        "",
        "猫\n7 1\n3\n",
    );
    assert!(
        execute("fn main(){let mut v=vec![Some(1),None];let n=v.pop().unwrap().unwrap();}")
            .is_err()
    );
}
#[test]
fn removal_before_promotion_checks_mutability_and_returns_none() {
    check(
        r#"use std::collections::HashMap;fn main(){
        let mut m=HashMap::new();m.remove(&'x');
        let old=m.remove(&'y');println!("{} {}",old.is_none(),m.len());
        m.insert('x',1);println!("{}",m.len());
        let mut t=HashMap::new();let gone=t.remove(&(1,2));t.insert((1,2),3);
        println!("{} {}",gone.is_none(),t.len());
    }"#,
        "",
        "true 0\n1\ntrue 1\n",
    );
    assert!(execute(
        "use std::collections::HashMap;fn main(){let m=HashMap::new();m.remove(&'x');}"
    )
    .is_err());
    assert!(execute(
        "use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.remove('x');}"
    )
    .is_err());
}
