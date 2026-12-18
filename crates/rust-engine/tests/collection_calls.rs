use algovision_trace::Action;
use rust_engine::execute;
fn run(src: &str) -> Vec<String> {
    execute(src)
        .unwrap()
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}
#[test]
fn recursive_local_calls_with_collections_and_format() {
    assert_eq!(
        run(r#"
use std::collections::{BTreeSet,VecDeque};
fn main(){
    let mut s=BTreeSet::new();let mut q=VecDeque::new();
    fn dfs(n:i32,s:&mut BTreeSet<(i32,i32)>,q:&mut VecDeque<(i32,i32)>){
        if n==0{return;}
        if s.insert((n,n+1)){q.push_back((n,n+1));dfs(n-1,s,q);}
    }
    fn label(s:&BTreeSet<(i32,i32)>)->String{format!("{} {:?}",s.len(),s.first().unwrap())}
    dfs(3,&mut s,&mut q);
    println!("{}",label(&s));
    while let Some((x,y))=q.pop_front(){println!("{x} {y}");}
}"#),
        ["3 (1, 2)", "3 4", "2 3", "1 2"]
    );
}
#[test]
fn returning_and_forwarding_maps_and_tuples() {
    assert_eq!(
        run(r#"
use std::collections::{BTreeMap,HashMap};
fn make()->BTreeMap<i32,i32>{let mut m=BTreeMap::new();m.insert(2,4);m}
fn bump(m:&mut BTreeMap<i32,i32>,p:(i32,i32)){*m.entry(p.0).or_default()+=p.1;}
fn add(m:&mut BTreeMap<i32,i32>){bump(m,(2,3));}
fn take(m:BTreeMap<i32,i32>)->(i32,i32){return (2,m[&2]);}
fn hm(m:&mut HashMap<i32,i32>){m.insert(7,8);}
fn main(){let mut m=make();add(&mut m);let (x,y)=take(m);
let mut h=HashMap::new();hm(&mut h);println!("{x} {y} {}",h[&7]);}
"#),
        ["2 7 8"]
    );
}
#[test]
fn owned_set_return_shadowed_refs_and_tuple_fields() {
    assert_eq!(
        run(r#"
use std::collections::{BTreeSet,BinaryHeap,HashSet};
fn make()->BTreeSet<i32>{BTreeSet::from([4,1])}
fn add(mut s:BTreeSet<i32>)->BTreeSet<i32>{s.insert(7);s}
fn edit(s:&mut BTreeSet<i32>){s.insert(2);let s=3;println!("{s}");}
fn pair(p:&mut (i32,i32))->(i32,i32){p.0+=1;*p}
fn fill(h:&mut BinaryHeap<i32>,s:&mut HashSet<i32>){h.push(4);s.insert(1);}
fn main(){
let mut s=add(make());edit(&mut s);println!("{s:?}");
let mut p=(1,2);println!("{}",pair(&mut p).0);println!("{:?}",p);
let mut h=BinaryHeap::new();let mut a=HashSet::new();fill(&mut h,&mut a);println!("{} {}",h.pop().unwrap(),a.contains(&1));
}"#),
        ["3", "{1, 2, 4, 7}", "2", "(2, 2)", "4 true"]
    );
}
#[test]
fn reject_wrong_kinds_moves_and_aliasing() {
    for code in [
"fn f(s:&BTreeSet<i32>){}fn main(){let s=HashSet::new();f(&s);}",
"fn f(s:&mut BTreeSet<i32>,t:&BTreeSet<i32>){}fn main(){let mut s=BTreeSet::new();f(&mut s,&s);}",
"fn f(s:BTreeSet<i32>){}fn main(){let s=BTreeSet::new();f(s);f(s);}",
"fn f(s:&BTreeSet<i32>){s.insert(1);}fn main(){let s=BTreeSet::new();f(&s);}",
"fn f()->BTreeSet<i32>{HashSet::new()}fn main(){let s=f();}",
"fn f(s:&BTreeSet<(i32,i32)>){}fn main(){let s=BTreeSet::from([1,2]);f(&s);}",
]{
assert!(execute(&format!("use std::collections::{{HashSet,BTreeSet}};{code}")).is_err(),"{code}");
}
}

#[test]
fn empty_returns_replacement_and_tuple_sequences() {
    assert_eq!(
        run(r#"
use std::collections::{BTreeSet, VecDeque};
fn empty()->VecDeque<(usize,usize)>{VecDeque::new()}
fn drain(mut q:VecDeque<(usize,usize)>)->(usize,usize){q.pop_front().unwrap()}
fn append(v:&mut Vec<(i32,i32)>){v.push((4,5));}
fn replace(s:&mut BTreeSet<i32>){*s=BTreeSet::from([3,1]);}
fn main(){
    let mut q=empty(); q.push_back((5,6));let (x,y)=drain(q);println!("{x} {y}");
    let mut v=vec![(1,2)];append(&mut v);println!("{:?}",v);
    let mut s=BTreeSet::new();replace(&mut s);println!("{s:?}");
}"#),
        ["5 6", "[(1, 2), (4, 5)]", "{1, 3}"]
    );
}

#[test]
fn reassign_owned_returns_and_query_lengths() {
    assert_eq!(
        run(r#"
use std::collections::BTreeSet;
fn init()->BTreeSet<(i32,i32)>{BTreeSet::from([(1,2)])}
fn step(mut s:BTreeSet<(i32,i32)>)->BTreeSet<(i32,i32)>{s.insert((3,4));s}
fn main(){let mut a=BTreeSet::new();a=init();a=step(a);
println!("{} {} {} {a:?}",a.len(),init().len(),init().is_empty());}
"#),
        ["2 1 false {(1, 2), (3, 4)}"]
    );
}

#[test]
fn forward_tuple_lookup_to_borrowed_helper() {
    assert_eq!(
        run(r#"use std::collections::BTreeSet;
    fn sum(p:&(i32,i32))->i32{p.0+p.1}
    fn main(){let s=BTreeSet::from([(2,3)]);let p=s.get(&(2,3)).unwrap();println!("{}",sum(p));}
    "#),
        ["5"]
    );
}
