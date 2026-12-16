use algovision_trace::Action;
use rust_engine::execute;
fn output(s: &str, want: &str) {
    let trace = execute(s).unwrap();
    assert!(trace
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text==want)));
}
#[test]
fn branches_and_missing_child() {
    let s="struct N{key:i32,left:Option<Box<N>>,right:Option<Box<Self>>}fn main(){let tree=N{key:8,left:Some(Box::new(N{key:2,left:None,right:None})),right:None};let v=tree.left.as_ref().unwrap().key;let empty=tree.right.is_none();println!(\"{} {} {}\",tree.key,v,empty);}";
    output(s, "8 2 true");
    for bad in [
        s.replace("tree.left", "tree.right"),
        s.replace("right:None", "right:4"),
        s.replace("left:Some", "key:Some"),
    ] {
        assert!(execute(&bad).is_err());
    }
}
#[test]
fn types_and_chain() {
    output("fn first<T:Copy,U:Copy>(x:T,y:U)->T{x}fn main(){let a=[1,2,4,3,1];let b=a.iter().copied().skip_while(|&x|x<2).map(|x|x+1).take_while(|&y|y!=4).filter_map(|z|Some(z*2)).sum::<i32>();let v=first(b,5);println!(\"{}\",v);}","16");
    assert!(execute("fn main(){let a=[1];let b=a.iter().filter_map(|x|3).count();}").is_err());
}
