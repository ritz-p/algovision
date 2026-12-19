use algovision_trace::Action;
use rust_engine::{execute, run_profile};

fn check(src: &str, expected: &str) {
    let events = execute(src).unwrap_or_else(|e| panic!("{:?}", e));
    let output: String = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(format!("{text}\n")),
            _ => None,
        })
        .collect();
    assert_eq!(output, expected);
    assert_eq!(
        run_profile(src, "", Default::default()).unwrap().output,
        expected
    );
}

#[test]
fn captures() {
    check(
        r#"fn main(){
 let a=vec![4,7];let offset=2;
 let g=|i:usize,j:usize|->i64{let x=a[i]+offset; if i==j{return x;} x+a[j]};
 let offset=9;
 let h=|x:i64| x+offset;
 println!("{} {} {}",g(0,1),g(1,1),h(3));
}"#,
        "13 9 12\n",
    );
}
#[test]
fn map() {
    check(
        r#"use std::collections::BTreeMap;
fn main(){let mut m=BTreeMap::new();m.insert(5,12);m.insert(2,6);
if let Some((&k,v))=m.iter_mut().next_back(){*v+=k;println!("{}",*v);}
let (&k,v)=m.iter_mut().next().unwrap();*v=4;
if let Some(x)=m.get_mut(&k){*x-=1;}
println!("{} {}",m[&2],m[&5]);
}"#,
        "17\n3 17\n",
    );
}
#[test]
fn strings() {
    check(
        r#"use std::collections::VecDeque;
fn main(){let mut q:VecDeque<String>=VecDeque::new();
q.push_back(String::from("cat"));q.push_front("dog".to_string());
println!("{}",q.front().unwrap());
while let Some(x)=q.pop_back(){println!("{}",x);}
q.push_back(String::from("猫"));println!("{}",q.pop_front().unwrap());
}"#,
        "dog\ncat\ndog\n猫\n",
    );
    check(
        r#"use std::collections::VecDeque;
fn main(){let mut q=VecDeque::new();
q.push_back((String::from("1"),0));
while let Some((s,n))=q.pop_front(){println!("{} {}",s,n);if n<1 {q.push_back((format!("{}0",s),n+1));}}
}"#,
        "1 0\n10 1\n",
    );
}

#[test]
fn queue_types() {
    check(
        r#"use std::collections::VecDeque;
fn main(){
let mut q:VecDeque<Vec<char>>=VecDeque::new();
let s=vec!['a','b'];q.push_back(s.clone());
while let Some(x)=q.pop_front(){println!("{}",x[1]);}
}"#,
        "b\n",
    );
    assert!(execute("use std::collections::VecDeque;fn main(){let mut q:VecDeque<String>=VecDeque::new();q.push_back(3);}").is_err());
}
#[test]
fn empty_map() {
    check(
        r#"use std::collections::BTreeMap;fn main(){let mut m:BTreeMap<i64,i64>=BTreeMap::new();
if let Some((&k,_))=m.iter_mut().next_back(){println!("{k}");}else{println!("empty");}
m.insert(10,1);if let Some((&k,_))=m.iter_mut().next_back(){*m.entry(k/2).or_insert(0)+=1;if let Some(v)=m.get_mut(&k){*v-=1;if *v==0{m.remove(&k);}}}
println!("{} {}",m.len(),m[&5]);}"#,
        "empty\n1 1\n",
    );
}

#[test]
fn lexical_closure_shadowing() {
    check(
        r#"fn main(){
 let f=5;
 let f=|x:i64| x+f;
 let g=|x:i64| f(x)*2;
 let f=|x:i64| x-1;
 println!("{} {}",g(3),f(4));
 let g=10;println!("{g}");
}"#,
        "16 3\n10\n",
    );
}
#[test]
fn entry_writeback_and_failed_unwrap() {
    check(
        r#"use std::collections::BTreeMap;
fn bump(x:&mut i64){*x+=1;}
fn main(){
 let mut m=BTreeMap::new();m.insert(1,10);
 let v=m.get_mut(&1).unwrap();bump(v);
 println!("{}",m[&1]);
 if let Some((_,x))=m.iter_mut().next_back(){bump(x);}
 println!("{}",m[&1]);
}"#,
        "11\n12\n",
    );
    for method in ["get_mut(&1)", "iter_mut().next()", "iter_mut().next_back()"] {
        let src=format!("use std::collections::BTreeMap;fn main(){{let mut m:BTreeMap<i64,i64>=BTreeMap::new();let _=m.{method}.unwrap();}}");
        assert!(execute(&src).unwrap_err().message.contains("unwrap"));
    }
}

#[test]
fn capture_scopes_and_unit_calls() {
    check(
        r#"fn main(){let x=vec![1];let y=x;let f=||{let x=2;x};let show=|n:i64|println!("{n}");show(f());println!("{}",y[0]);}"#,
        "2\n1\n",
    );
    check(
        r#"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,10);let v=m.get_mut(&1).unwrap();{let m=0;*v+=1;println!("{m}");}println!("{}",m[&1]);}"#,
        "0\n11\n",
    );
}
#[test]
fn closure_argument_layout() {
    let src = r#"fn main(){let a=vec!['猫'];let f=|xs:Vec<char>|{println!("{}",a[0]);xs[0]};println!("{}",f(vec!['a','b']));}"#;
    check(src, "猫\na\n");
    let events = execute(src).unwrap();
    let enter = events
        .iter()
        .find(|e| matches!(e.action, Action::FunctionEntered { .. }))
        .unwrap();
    let args = &enter.flow.as_ref().unwrap().args;
    assert_eq!(args.len(), 2);
    assert!(args.iter().all(|a| a.kind.as_deref() == Some("Vec<char>")));
}

#[test]
fn literal_braces_are_not_captures() {
    check(
        r#"fn main(){
 let x=vec![1];let y=x;
 let f=||println!("{{x}}");f();
 let b=42;let h=||println!("{{{b}}} {}","{x}");h();
}"#,
        "{x}\n{42} {x}\n",
    );
}
#[test]
fn typed_empty_queues() {
    check(
        r#"use std::collections::VecDeque;
fn size(q:VecDeque<String>)->usize{q.len()}
fn make()->VecDeque<String>{VecDeque::<String>::new()}
fn main(){
 println!("{}",size(VecDeque::<String>::new()));
 let mut q=make();q.push_back(String::from("hi"));println!("{}",q.pop_back().unwrap());
}"#,
        "0\nhi\n",
    );
}

#[test]
fn moved_entry_binding_keeps_owner() {
    check(
        r#"use std::collections::BTreeMap;
fn main(){let mut m=BTreeMap::new();m.insert(1,10);
 let v=m.get_mut(&1).unwrap();let mut w=v;*w+=1;println!("{}",m[&1]);
}"#,
        "11\n",
    );
}
#[test]
fn captured_origins_before_shadow() {
    let trace = execute(r#"fn main(){let x=7;let f=||x+1;let x=9;println!("{}",f());}"#).unwrap();
    let x = trace
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="x"))
        .unwrap();
    let enter = trace
        .iter()
        .find(|e| matches!(e.action, Action::FunctionEntered { .. }))
        .unwrap();
    assert_eq!(enter.flow.as_ref().unwrap().args[0].inputs[0].step, x.step);
}

#[test]
fn block_function_precedes_outer_values() {
    check(
        r#"fn main(){let f=0; {fn f()->i64{3} println!("{}",f());}
    let f=||4;
    {println!("{}",f());fn f()->i64{5} let h=||f();println!("{}",h());let f=||6;let g=||f();println!("{}",g());}
    println!("{}",f());
    }"#,
        "3\n5\n5\n6\n4\n",
    );
}
#[test]
fn owned_char_vector_patterns() {
    check(
        r#"use std::collections::VecDeque;
    fn main(){let mut q:VecDeque<Vec<char>>=VecDeque::new();
    q.push_back(vec!['b','a']);q.push_back(vec!['y','x']);
    if let Some(mut row)=q.pop_front(){row.sort();println!("{}",row[0]);}
    match q.pop_back(){Some(mut row)=>{row.sort();println!("{}",row[0]);},None=>{}}
    }"#,
        "a\nx\n",
    );
}
#[test]
fn entry_patterns_check_before_binding() {
    check(
        r#"use std::collections::BTreeMap;
    fn main(){let mut m=BTreeMap::new();m.insert(1,10);
    match m.get_mut(&1){Some(0)=>println!("zero"),Some(v)=>println!("{v}"),None=>{}}
    match m.get_mut(&1){Some(8..=11)=>println!("range"),_=>{}}
    match m.iter_mut().next(){Some((&2,v))=>*v=0,Some((&1,v))=>*v+=3,_=>{}}
    println!("{}",m[&1]);}"#,
        "10\nrange\n13\n",
    );
}

#[test]
fn empty_vector_payloads_do_not_imply_characters() {
    check(
        r#"use std::collections::{HashMap,VecDeque};
    fn main(){
        let mut m=HashMap::new();let flags=vec![false;0];m.insert('x',flags);
        if let Some(mut flags)=m.remove(&'x'){flags.push(true);println!("{}",flags[0]);}
        let mut q:VecDeque<Vec<char>>=VecDeque::new();
        let v=vec!['a';0];q.push_back(v);
        if let Some(mut row)=q.pop_front(){row.sort();row.push('z');row.push('b');row.sort();println!("{}",row[0]);}
    }"#,
        "true\nb\n",
    );
}

#[test]
fn owned_closure_arguments_move_once() {
    let src = r#"fn main(){let xs=vec![1];let f=|v:Vec<i64>|v.len();println!("{}",f(xs));}"#;
    check(src, "1\n");
    let events = execute(src).unwrap();
    let enter = events
        .iter()
        .find(|e| matches!(e.action, Action::FunctionEntered { .. }))
        .unwrap();
    assert_eq!(
        enter.flow.as_ref().unwrap().args[0].moved,
        Some(("xs".to_string(), 0))
    );
    let invalid =
        r#"fn main(){let xs=vec![1];let f=|v:Vec<i64>|v.len();f(xs);println!("{}",xs[0]);}"#;
    assert!(execute(invalid).is_err());
    assert!(run_profile(invalid, "", Default::default()).is_err());
    check(
        r#"fn main(){let xs=vec![1];let f=|v:Vec<i64>|v.len();f(xs.clone());println!("{}",xs[0]);}"#,
        "1\n",
    );
}
#[test]
fn empty_queue_cloned_defaults() {
    check(
        r#"use std::collections::VecDeque;
    fn main(){let mut q:VecDeque<String>=VecDeque::new();
        let first=q.front();println!("[{}]", first.cloned().unwrap_or_default());
        q.push_back(String::from("x"));
        println!("{}",q.front().cloned().unwrap());
        q.pop_back();println!("[{}]",q.back().cloned().unwrap_or_default());
    }"#,
        "[]\nx\n[]\n",
    );
}

#[test]
fn parameter_shadows_outer_function_during_capture() {
    check(
        r#"fn main(){
        fn x()->i64{0}
        fn run(x:i64){let f=||x+1;println!("{}",f());}
        run(2);
    }"#,
        "3\n",
    );
}
