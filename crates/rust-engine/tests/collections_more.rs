use algovision_trace::Action;
use rust_engine::execute;
fn check(body: &str, expected: &str) {
    let src = format!("fn main(){{{body}}}");
    let events = execute(&src).unwrap_or_else(|e| panic!("{body} {e:?}"));
    let out = events
        .iter()
        .filter_map(|e| {
            if let Action::Output { text } = &e.action {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("");
    assert_eq!(out, expected, "{body}");
}

#[test]
fn refs() {
    check(
        r#"let mut m=HashMap::new();m.insert(1,9);let mut s=HashSet::new();s.insert(1);let a=vec![1];for k in &a{if let Some(x)=m.get(k){println!("{} {}",x,s.contains(k));}}"#,
        "9 true",
    )
}
#[test]
fn tuple() {
    check(
        r#"let mut l=1;let mut r=2;let t=1;(l,r)=match t{1=>(r,l),_=>(0,0)};println!("{} {}",l,r);"#,
        "2 1",
    )
}
#[test]
fn mutable() {
    check(
        r#"let mut a=vec![2,4,6];for (i,x) in a.iter_mut().enumerate(){*x+=i;if i==1{break;}}println!("{:?}",a);"#,
        "[2, 5, 6]",
    )
}
#[test]
fn rows() {
    check(
        r#"let mut a=vec![vec![];2];a[1].push(7);a[1].push(4);a.iter_mut().for_each(|v|v.sort_unstable());println!("{:?}",a);"#,
        "[[], [4, 7]]",
    )
}
#[test]
fn strings() {
    check(
        r#"let mut s=String::from("ab猫");println!("{} {}",s.contains('猫'),s.contains("ab"));let t=s.split_off(1);for c in t.chars().rev(){print!("{c}");}println!("{}",s);"#,
        "true true猫ba",
    );
    assert!(execute("fn main(){let mut s=String::from(\"猫\");let x=s.split_off(1);}").is_err());
}

#[test]
fn nested_sets() {
    check(
        r#"let mut a=vec![BTreeSet::new();2];a[1].insert(3);a[1].insert(1);a[1].insert(3);println!("{} {} {}",a[0].len(),a[1].contains(&1),a[1].iter().join(" "));"#,
        "0 true 1 3",
    )
}
#[test]
fn nested_maps() {
    check(
        r#"let mut m:Vec<HashMap<usize,usize>>=vec![HashMap::new();2];m[0].insert(2,6);m[0].insert(2,9);println!("{} {} {}",m[1].len(),m[0].contains_key(&2),m[0].get(&2).unwrap());"#,
        "0 true 9",
    )
}
#[test]
fn ref_rejects() {
    assert!(execute("fn main(){let a=vec![1];for x in a.iter_mut(){*x+=1;}}").is_err());
    assert!(execute("fn main(){let mut a=vec![1];for x in a.iter_mut(){a.push(3);}}").is_err())
}

#[test]
fn iter_rows() {
    check(
        r#"let mut a=vec![vec![2,1];2];for row in a.iter_mut(){row.sort();}println!("{:?}",a);"#,
        "[[1, 2], [1, 2]]",
    )
}
#[test]
fn vec_split() {
    check(
        r#"let mut a=vec!['a','b','c'];let t=a.split_off(1);println!("{} {}",a[0],t[0]);"#,
        "a b",
    )
}
#[test]
fn btree_ref() {
    check(
        r#"let mut a=BTreeSet::new();a.insert(3);let v=vec![3];for x in &v{println!("{}",a.contains(x));}"#,
        "true",
    )
}
#[test]
fn borrowed_mut_loop() {
    check(
        r#"let mut a=vec![3,4];for x in &mut a{*x+=1;}println!("{:?}",a);"#,
        "[4, 5]",
    )
}

#[test]
fn review_regressions() {
    check(
        r#"let a=BTreeSet::from([1]);let b=BTreeSet::from([2]);println!("{}",a<b);"#,
        "true",
    );
    check(
        r#"let mut a=vec![255u8];for x in a.iter_mut(){*x=x.saturating_add(1);}println!("{:?}",a);"#,
        "[255]",
    );
    check(
        r#"let mut a=vec![1,2];a.iter_mut().for_each(|x|{if *x==1{return;}*x+=1;});println!("{:?}",a);"#,
        "[1, 3]",
    );
}
#[test]
fn splitted_origins() {
    let e =
        execute("fn main(){let n=7;let mut a=vec![n,n];let b=a.split_off(1);let x=b[0];}").unwrap();
    let from = e
        .iter()
        .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="a"))
        .unwrap();
    for (i, name) in ["a", "b"].iter().enumerate() {
        let dest=e.iter().find(|e|matches!(&e.action,Action::VariableChanged{name:n,..}|Action::ArrayCreated{name:n,..} if n==name && e.step>from.step)).unwrap();
        let cell = dest.flow.as_ref().unwrap().data.cells[0][0];
        assert_eq!((cell.step, cell.index), (from.step, Some(i)));
    }
}

#[test]
fn tuple_destination_width() {
    check(
        r#"let mut a=0u8;let mut b=0u8;(a,b)=("256".parse().unwrap_or_default(),0);println!("{} {}",a,b);"#,
        "0 0",
    );
}
#[test]
fn mutable_helpers() {
    check(
        r#"fn bump(v:&mut Vec<i64>){for x in v.iter_mut(){*x+=1;}}fn sort_row(v:&mut Vec<i64>){v.sort();}let mut a=vec![vec![2,1];2];for row in a.iter_mut(){sort_row(row);bump(row);}println!("{:?}",a);"#,
        "[[2, 3], [2, 3]]",
    );
}
#[test]
fn equal_writes_are_visible() {
    let events =
        execute("fn main(){let n=1;let mut a=vec![1];for x in a.iter_mut(){*x=n;}let y=a[0];}")
            .unwrap();
    let write = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="x"))
        .unwrap();
    let back = events
        .iter()
        .find(|e| matches!(&e.action,Action::ArrayWrite{name,..} if name=="a"))
        .unwrap();
    assert_eq!(back.flow.as_ref().unwrap().data.inputs[0].step, write.step);
}

#[test]
fn split_keeps_integer_type() {
    check(
        r#"let mut a=vec![255u8];let b=a.split_off(0);println!("{}",b[0].saturating_add(1));"#,
        "255",
    );
}

#[test]
fn guard_boundary() {
    let events=execute("fn main(){let mut a=vec![1,2];a.iter_mut().for_each(|x|{if *x==1{return;}*x+=1;});let y=a[1];}").unwrap();
    let y = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="y"))
        .unwrap();
    assert!(y.flow.as_ref().unwrap().guard.is_none());
    assert!(execute(
        "fn main(){let mut a=vec![1,2];let mut sum=0;a.iter_mut().for_each(move |x|{sum+=*x;});}"
    )
    .is_err());
}
#[test]
fn split_mutable_references() {
    check(
        r#"fn tail(v:&mut Vec<i64>)->Vec<i64>{v.split_off(1)}let mut v=vec![1,2];let b=tail(&mut v);println!("{:?} {:?}",v,b);"#,
        "[1] [2]",
    );
    check(
        r#"fn end(s:&mut String)->String{s.split_off(1)}let mut v=String::from("a猫");let b=end(&mut v);println!("{} {}",v,b);"#,
        "a 猫",
    );
    assert!(execute("fn main(){fn tail(v:&mut [i64])->Vec<i64>{v.split_off(1)}let mut a=vec![1,2];let b=tail(&mut a);}").is_err());
}
