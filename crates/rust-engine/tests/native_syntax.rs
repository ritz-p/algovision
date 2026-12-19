//! The native and interpreter paths consume the same closed, synthetic programs.
//! No user source, files or external compiler processes are involved.
use algovision_trace::Action;
use rust_engine::{execute, run_profile};
use std::cell::RefCell;

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}
macro_rules! println {
    ($($args:tt)*) => {{
        use std::fmt::Write;
        OUTPUT.with(|out|writeln!(out.borrow_mut(),$($args)*).unwrap());
    }};
}
macro_rules! compare {
    ($($src:tt)*) => {{
        $($src)*
        main();
        let expected=OUTPUT.with(|out|out.take());
        let src=stringify!($($src)*);
        let events=execute(src).unwrap_or_else(|e|panic!("{src}: {e:?}"));
        let text=events.iter().filter_map(|e|if let Action::Output{text}=&e.action{Some(format!("{text}\n"))}else{None}).collect::<String>();
        assert_eq!(text,expected,"{src}");
        assert_eq!(run_profile(src,"",Default::default()).unwrap().output,expected,"{src}");
    }};
}
// Keep the exact idioms whose behavior is under test, including tiny Vecs.
#[test]
#[allow(
    clippy::useless_vec,
    clippy::vec_init_then_push,
    clippy::iter_cloned_collect,
    clippy::unnecessary_to_owned
)]
fn compare_native_syntax() {
    compare! {fn main(){let mut v=vec![]; let row=vec![3usize,4]; v.push(row); println!("{}",v[0][1]);}}
    compare! {fn main(){let mut v=vec![]; let a=vec![3,4]; v.push((1,a)); println!("{}",v[0].1[1]);}}
    compare! {fn main(){let mut a=vec![vec![0;2];2]; a[1]=vec![1,2]; println!("{}",a[1][1]);}}
    compare! {fn main(){let mut v=vec![vec![1,2]];let last=v[0].pop().unwrap();println!("{}",last);}}
    compare! {fn main(){let a=vec![vec![1,2]]; println!("{}",a[0].contains(&2));}}
    compare! {fn main(){let mut seen=vec![vec![vec![false;2];2];2];seen[1][1][0]=true;println!("{}",seen[1][1][0]);}}
    compare! {fn main(){let a=vec![(0,false);4];println!("{}",a[1].1);}}
    compare! {fn main(){let mut a=vec![None;3];a[1]=Some(true);println!("{}",a[1].unwrap());}}
    compare! {fn main(){use std::collections::HashSet;let mut v=vec![];let mut s=HashSet::new();s.insert(1);v.push(s);println!("{}",v[0].contains(&1));}}
    compare! {fn main(){use std::collections::HashMap;let mut v=vec![];let mut m=HashMap::new();m.insert(1,2);v.push(m);println!("{}",v[0][&1]);}}
    compare! {fn main(){use std::collections::HashMap;let mut m=HashMap::new();let c=m.entry(1).or_insert(0);*c+=1;println!("{}",m[&1]);}}
    compare! {fn main(){use std::collections::BTreeMap;let mut m=BTreeMap::new();m.entry(1).or_insert(vec![]).push(3);println!("{}",m[&1][0]);}}
    compare! {fn main(){use std::collections::HashMap;let mut m=HashMap::new();m.insert(1,3);let v:Vec<_>=m.values().cloned().collect();println!("{}",v[0]);}}
    compare! {fn main(){use std::collections::BTreeMap;let mut m=BTreeMap::new();m.insert(1,3);let mut it=m.range(1..);println!("{}",it.next().unwrap().1);}}
    compare! {fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push(Reverse(3));h.push(Reverse(1));let Reverse(x)=h.pop().unwrap();println!("{}",x);}}
    compare! {fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push((Reverse(3),2));h.push((Reverse(1),4));let (Reverse(x),y)=h.pop().unwrap();println!("{} {}",x,y);}}
    compare! {fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push(Reverse((3,2)));h.push(Reverse((1,4)));let Reverse((x,y))=h.pop().unwrap();println!("{} {}",x,y);}}
    compare! {fn main(){let a=vec![1];let b=vec![2];for (x,y) in a.iter().zip(b.iter()){println!("{}",*x.min(y));}}}
    compare! {fn main(){let mut s="".to_string();s+=&3.to_string();println!("{}",s);}}
    compare! {fn main(){let a=('a'..='z').collect::<Vec<char>>();println!("{}",a[25]);}}
    compare! {fn main(){let a="10".to_string();println!("{}",usize::from_str_radix(&a,2).unwrap());}}
    compare! {fn main(){println!("{}",char::from_digit(10,16).unwrap());}}
    compare! {fn main(){let mut s=0;for i in (1..6).step_by(2){s+=i;}println!("{}",s);}}
    compare! {fn main(){for i in 1..{if i==3{println!("{}",i);break;}}}}
    compare! {fn main(){let a=vec![1,3];let i=a.binary_search(&2).unwrap_or_else(|i|i);println!("{}",i);}}
    compare! {struct S{x:usize}impl S{fn new(x:usize)->Self{Self{x}}}fn main(){let s=S::new(3);println!("{}",s.x);}}
    compare! {fn main(){let mut a=vec![vec![false;2];2];a[1][1]=true;println!("{}",a[1][1]);}}
    compare! {fn main(){let mut g=vec![vec![];2];g[0].push(1);println!("{}",g[0][0]);}}
    compare! {fn main(){let a=vec![vec![vec![1;2];2];2];println!("{}",a[1][1][0]);}}
    compare! {fn main(){let mut v=vec!["b".to_string(),"a".to_string()];v.sort();println!("{}",v[0]);}}
}
