use algovision_trace::Action;
use rust_engine::execute;

fn output(source: &str) -> String {
    execute(source)
        .unwrap()
        .into_iter()
        .find_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .unwrap()
}
#[test]
fn reference_updates_and_nested_calls() {
    let source="fn inc(v:&mut i32){*v+=1;}fn update(a:&mut [i32],count:&mut i32){a.swap(0,1);inc(&mut count);}fn get(a:&[i32])->i32{a[0]}fn main(){let mut items=[1,2];let mut k=0;update(&mut items,&mut k);println!(\"{} {}\",get(&items),k);}";
    assert_eq!(output(source), "2 1");
    for bad in [
        "fn f(a:&[i32]){a[0]=7;}fn main(){let x=[1];f(&x);}",
        "fn f(a:&mut Vec<i32>){a.push(2);}fn main(){let x=vec![1];f(&mut x);}",
        "fn f(a:&mut i32,b:&mut i32){}fn main(){let mut x=0;f(&mut x,&mut x);}",
        "fn f(a:&mut [i32]){a.push(1);}fn main(){let mut x=vec![0];f(&mut x);}",
    ] {
        assert!(execute(bad).is_err(), "{bad}")
    }
}
#[test]
fn map_struct_queue_roundtrip() {
    let source = include_str!("../../../examples/collections.rs");
    assert_eq!(output(source), "訪問数 = [0, 2, 1, 1]　最後の頂点 = 3");
    assert_eq!(output("struct Pair{a:i32,b:i32} fn main(){let mut p=Pair{b:3,a:1}; p.a+=p.b; let mut d=VecDeque::new();d.push_front(p.a);d.push_back(8);let mut m=HashMap::new();m.insert(4,d.pop_back().unwrap());m.insert(4,7);let v=*m.get(&4).unwrap();m.remove(&4);println!(\"{} {} {} {}\",v,d.pop_front().unwrap(),m.contains_key(&4),m.len());}"),"7 4 false 0");
}
#[test]
fn reject_invalid_containers() {
    for code in [
        "let d=VecDeque::new();let k=d.front().unwrap();",
        "let mut m=HashMap::new();let v=m[&7];",
        "let mut m=HashMap::new();m.push(8);",
        "let mut m=HashMap::new();for i in 0..4097{m.insert(i,i);}",
        "let p=Point{x:1,y:2};",
        "let mut d=VecDeque::new();for i in 0..8193{d.push_back(i);}",
    ] {
        assert!(execute(&format!("fn main(){{{code}}}")).is_err(), "{code}")
    }
    assert!(execute("struct Point{x:i32}fn main(){let p=Point{x:2};p.x=3;}").is_err());
    assert!(execute("use std::io;fn main(){}").is_ok());
    assert!(execute("use std::fs;fn main(){}").is_err());
}
#[test]
fn deque_iteration_and_search_hint() {
    let source = include_str!("../../../examples/bfs.rs")
        .replace(
            "let mut q = vec![0];",
            "let mut q = VecDeque::new();q.push_back(0);",
        )
        .replace(
            "while q.len() > 0 && seen[goal] == 0 {",
            "while let Some(u) = q.pop_front() {",
        )
        .replace("let u = q.remove(0);", "")
        .replace("q.push(v)", "q.push_back(v)");
    let events = execute(&source).unwrap();
    assert!(events.iter().any(|e|matches!(&e.action,Action::ArrayCreated{hint:Some(h),..} if h.mode=="graph"&&h.fields["frontier"]=="q")));
    assert_eq!(output(&source), "[6, 4, 1, 0]");
    assert!(execute(
        "fn main(){let mut q=VecDeque::new();while let Some(x)=q.pop_back(){println!(\"{}\",x);}}"
    )
    .unwrap()
    .iter()
    .all(|e| !matches!(e.action, Action::Output { .. })));
}
