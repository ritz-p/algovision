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
fn variable_counts() {
    check(
        r#"fn main(){let a=vec![1,2,3,4];let n=1;let k=2;
 let x=a.iter().skip(n).take(k).sum::<i32>();
 let b=a.iter().map(|&x|x*2).skip(n).take(k).collect::<Vec<_>>();
 println!("{x} {b:?}");}"#,
        "5 [4, 6]\n",
    );
}
#[test]
fn lookup() {
    check(
        r#"fn main(){let a=vec![2,3];let x=a.get(0).unwrap();let y=a.last().unwrap();
 let c=vec!['猫'];let z=c.get(1).unwrap_or(&'?');let v=vec![(1,2),(3,4)];
 let t=v.last().unwrap();println!("{} {} {} {}",*x,*y,*z,t.1);
 if let Some(&item)=a.get(1){println!("{item}");}
 }"#,
        "2 3 ? 4\n3\n",
    );
}
#[test]
fn windows() {
    check(
        r#"fn main(){let a=vec![(2,3),(4,5),(7,6)];let win=a.windows(2);
 for (i,w) in win.enumerate(){println!("{} {}",i,w[1].0-w[0].0);}
 let b=vec![3,4,2];let n=b.windows(2).map(|w|w[0]+w[1]).sum::<i32>();
 let ok=b.windows(2).any(|w|w[0]>w[1]);let empty=b.windows(9).count();
 println!("{n} {ok} {empty}");}"#,
        "0 2\n1 3\n13 true 0\n",
    );
    assert!(execute("fn main(){let a=vec![1];for w in a.windows(0){} }").is_err());
}
#[test]
fn reference_comparisons_and_sort() {
    check(
        r#"fn main(){let mut a=vec![(1,1),(1,3),(0,4)];
 a.sort_by(|x,y|x.0.cmp(&y.0).then_with(||y.1.cmp(&x.1)));
 let b=vec![2,3,4];let p=4;let n=b.iter().filter(|x|x < &&p).count();
 println!("{a:?} {n}");}"#,
        "[(0, 4), (1, 3), (1, 1)] 2\n",
    );
}

#[test]
fn strings_in_tuple_sort() {
    check(
        r#"fn main(){let mut v=vec![(String::from("Z"),1),(String::from("A"),2),(String::from("A"),3)];
 v.sort_by(|a,b|a.0.cmp(&b.0).then_with(||b.1.cmp(&a.1)));
 println!("{} {} {}",v[0].0,v[0].1,v[2].0);}"#,
        "A 3 Z\n",
    );
}
#[test]
fn empty_and_copied_lookup() {
    check(
        r#"fn main(){let a=vec![1,2];let b=a.get(9).copied().unwrap_or(8);
 let last=a.iter().last().unwrap();let c=vec!['猫'];let d=c.first().copied().unwrap();
 println!("{b} {} {d}",*last);}"#,
        "8 2 猫\n",
    );
}

#[test]
fn window_binding() {
    check(
        r#"fn main(){let a=vec![1,2];let win=a.windows(2);let a=vec![9];for w in win {println!("{}",w[0]);}println!("{}",a[0]);}"#,
        "1\n9\n",
    );
}
#[test]
fn borrowed_tuple_default() {
    check(
        r#"fn main(){let v=vec![(1,2)];let p=v.get(9).unwrap_or(&(0,0));let q=v.get(0).unwrap_or(&(9,9));println!("{} {}",p.0,q.1);}"#,
        "0 2\n",
    );
    assert!(execute("fn main(){let v=vec![(1,2)];let p=v.get(0).unwrap_or(&(1,2,3));}").is_err());
}
#[test]
fn count_order() {
    for stage in ["", ".map(|&x| x)"] {
        let source = r#"fn next(n:&mut usize)->usize{*n+=1;*n}
 fn main(){let a=vec![1,2,3,4];let mut n=0;let total=a.iter()STAGE.skip(next(&mut n)).take(next(&mut n)).sum::<i32>();println!("{} {}",total,n);}"#;
        check(&source.replace("STAGE", stage), "5 2\n");
    }
}

#[test]
fn singleton_tuple() {
    check(
        r#"fn main(){let v=vec![(7,)];let p=v.first().unwrap();println!("{} {}",p.0,v.get(0).copied().unwrap().0);}"#,
        "7 7\n",
    );
}
#[test]
fn named_cursor() {
    check(
        r#"fn main(){
let a=vec![1,2,3,4];let mut win=a.windows(2);
let found=win.any(|w|w[0]==1);
let left=win.len();
let all=win.all(|w|w[0]!=2);
println!("{} {} {} {}",found,left,all,win.count());
let mut win2=a.windows(2);let test=win2.any(|w|w[0]==1);
for (i,w) in win2.enumerate(){println!("{} {}",i,w[0]);}
let n=a.windows(2).map(|w|w[0]>0).count();println!("{n}");
}"#,
        "true 2 false 1\n0 2\n1 3\n3\n",
    );
}

#[test]
fn adapter_precedes_fold_seed() {
    for stage in ["", ".map(|&x|x)"] {
        let src = r#"fn next(n:&mut usize)->usize{*n+=1;*n}
 fn main(){let a=vec![10,20,30];let mut n=0;
 let t=a.iter()STAGE.take(next(&mut n)).fold(next(&mut n),|acc,x|acc+x);println!("{}",t);}"#;
        check(&src.replace("STAGE", stage), "12\n");
    }
}
#[test]
fn cloned_strings() {
    check(
        r#"fn main(){
 let v=vec![String::from("a")];let s=v.get(0).cloned().unwrap();
 let d=v.get(1).cloned().unwrap_or(String::from("fallback"));
 let e=v.get(2).cloned().unwrap_or_default();
 let a=vec![1,2];let p=a.get(1);
 println!("{s} {d} {} {}",e.len(),p.copied().unwrap());
 }"#,
        "a fallback 0 2\n",
    );
}

#[test]
fn named_missing_strings() {
    check(
        r#"fn main(){let v=vec![String::from("a")];
 let p=v.get(9);let t=p;let s=t.cloned().unwrap_or_default();
 let b=p.cloned().unwrap_or(String::from("b"));
 println!("{} {}",s.len(),b);
 }"#,
        "0 b\n",
    );
}

#[test]
fn discarded_window_results_keep_cursor() {
    check(
        r#"fn main(){
 let a=vec![1,2,3,4];let mut win=a.windows(2);
 win.any(|w|w[0]==1);let _=win.all(|w|w[0]==1);
 println!("{}",win.count());
 }"#,
        "1\n",
    );
}

#[test]
fn present_and_missing_borrowed_elements() {
    check(
        r#"fn main(){
 let v=vec![String::from("a")];
 let mut p=v.get(0);p=v.get(9);
 println!("{} {}",p.is_none(),p.cloned().unwrap_or_default().len());
 p=v.first();println!("{}",p.cloned().unwrap());
 p=None;println!("{}",p.cloned().unwrap_or_default().len());
}"#,
        "true 0\na\n0\n",
    );
}
#[test]
fn window_ignored_parameters() {
    check(
        r#"fn main(){
 let a=vec![1,2,3];let t=a.windows(2).any(|_|true);
 let n=a.windows(2).map(|_|1).sum::<i32>();
 println!("{} {}",t,n);
 }"#,
        "true 2\n",
    );
}
