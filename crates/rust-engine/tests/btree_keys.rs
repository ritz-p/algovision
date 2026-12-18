use algovision_trace::Action;
use rust_engine::execute;
fn run(body: &str) -> Vec<String> {
    let src = format!("use std::collections::BTreeSet; fn main(){{{body}}}");
    execute(&src)
        .unwrap()
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}
#[test]
fn sorted_unique_and_endpoints() {
    assert_eq!(
        run(r#"
let mut s=BTreeSet::from([5,1,5,2]);
println!("{s:?} {} {}",*s.get(&2).unwrap(),s.get(&3).is_none());
let x=s.pop_first();println!("{} {}",x.unwrap(),s.pop_last().unwrap());
while let Some(n)=s.pop_last(){println!("{n}");}
println!("{}",s.pop_first().is_none());
"#),
        ["{1, 2, 5} 2 true", "1 5", "2", "true"]
    );
}
#[test]
fn tuple_ranges_lookups_and_draining() {
    assert_eq!(
        run(r#"
let mut s=BTreeSet::from([(2,0),(1,3),(1,2),(1,3)]);
let key=(2,1);s.insert(key);
println!("{s:?} {} {}",s.len(),s.contains(&(2,1)));
let p=s.get(&(1,3));println!("{}",p.unwrap().1);
for &(x,y) in s.range((1,3)..=(2,0)){println!("{x} {y}");}
println!("{}",s.range(..(2,1)).next_back().unwrap().0);
s.remove(&(1,2));
let (a,b)=s.pop_last().unwrap();println!("{a} {b}");
while let Some((x,y))=s.pop_first(){println!("{x} {y}");}
println!("{:?}",s.pop_first().unwrap_or_default());
"#),
        [
            "{(1, 2), (1, 3), (2, 0), (2, 1)} 4 true",
            "3",
            "1 3",
            "2 0",
            "2",
            "2 1",
            "1 3",
            "2 0",
            "(0, 0)"
        ]
    );
}
#[test]
fn key_width_and_layout() {
    let events = execute(
        "use std::collections::BTreeSet;fn main(){let mut s=BTreeSet::new();s.insert((1,2,3));}",
    )
    .unwrap();
    assert!(events
        .iter()
        .any(|e| e.layout.as_deref() == Some("setTriples")));
    assert_eq!(
        run(
            r#"let mut s:BTreeSet<(i32,i32)>=BTreeSet::new();s.insert((2,3));println!("{:?}",s.first().unwrap());"#
        ),
        ["(2, 3)"]
    );
    for body in [
        "let mut s=BTreeSet::<i32>::new();s.insert((2,3));",
        "let mut s=BTreeSet::new();s.insert((1,2));s.pop_first();s.insert(1);",
        "let s=BTreeSet::from([(1,2),3]);",
        "let s=BTreeSet::from([(1,2)]);s.pop_first();",
    ] {
        assert!(execute(&format!(
            "use std::collections::BTreeSet;fn main(){{{body}}}"
        ))
        .is_err());
    }
}

#[test]
fn borrowed_get_keeps_key_and_value_history() {
    assert_eq!(
        run(
            r#"let s=BTreeSet::from([4,2]); if let Some(&x)=s.get(&2){println!("{x}");} if let Some(x)=s.get(&4){println!("{}",*x);}"#
        ),
        ["2", "4"]
    );
    let trace=execute("use std::collections::BTreeSet;fn main(){let s=BTreeSet::from([(1,2),(3,4)]);let k=(3,4);let got=s.get(&k);}").unwrap();
    let reads = trace
        .iter()
        .filter(|e| matches!(e.action, Action::ArrayRead { .. }))
        .collect::<Vec<_>>();
    assert_eq!(reads.len(), 2);
    for (i, e) in reads.iter().enumerate() {
        let data = &e.flow.as_ref().unwrap().data;
        assert_eq!(data.inputs[0].index, Some(2 + i));
        assert_eq!(data.indices.len(), 1);
    }
}

#[test]
fn direct_get_tuple_array_variables_and_membership_history() {
    assert_eq!(
        run(r#"
let s=BTreeSet::from([2]);let x=s.get(&2).unwrap();println!("{}",*x);
let keys=[(2,0),(1,3)];let a=BTreeSet::from(keys);
let b=BTreeSet::from(([(1,3),(2,0)]));println!("{a:?} {b:?}");
"#),
        ["2", "{(1, 3), (2, 0)} {(1, 3), (2, 0)}"]
    );
    let events=execute("use std::collections::BTreeSet;fn main(){let mut s=BTreeSet::new();s.insert(2);let present=s.contains(&2);}").unwrap();
    let result = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="present"))
        .unwrap();
    let inputs = &result.flow.as_ref().unwrap().data.inputs;
    assert_eq!(inputs.len(), 1);
    assert!(
        matches!(&events[inputs[0].step-1].action,Action::VariableChanged{name,..} if name=="s")
    );
}

#[test]
fn tuple_lookup_borrows_fields_but_pop_owns_them() {
    assert_eq!(
        run(r#"
let mut s=BTreeSet::from([(1,2)]);
if let Some((x,y))=s.get(&(1,2)){println!("{} {}",*x,*y);}
let opt=s.get(&(1,2));
if let Some((x,y))=opt{println!("{}",*x+*y);}
if let Some(&(x,y))=s.get(&(1,2)){println!("{}",x+y);}
let (a,b)=s.get(&(1,2)).unwrap();println!("{}",*a+*b);
let pair=opt.unwrap();println!("{:?}",*pair);
if let Some((x,y))=s.range((0,0)..).next(){println!("{}",*x+*y);}
if let Some((x,y))=s.pop_first(){println!("{}",x+y);}
"#),
        ["1 2", "3", "3", "3", "(1, 2)", "3", "3"]
    );
    assert!(execute("use std::collections::BTreeSet;fn main(){let mut s=BTreeSet::from([(1,2)]);if let Some((x,y))=s.pop_first(){let z=*x;}}").is_err());
}

#[test]
fn borrowed_set_loops_keep_the_tuple_reference() {
    assert_eq!(
        run(r#"
let s=BTreeSet::from([(1,2)]);
for p in &s{println!("{:?}",*p);}
for p in s.iter(){let (x,y)=p;println!("{}",*x+*y);}
for p in s.range((0,0)..){println!("{:?}",*p);}
for p in s.iter().copied(){println!("{}",p.1);}
for p in s{println!("{}",p.0);}
"#),
        ["(1, 2)", "3", "(1, 2)", "2", "1"]
    );
    for source in ["s.iter().copied()", "s"] {
        let src=format!("use std::collections::BTreeSet;fn main(){{let s=BTreeSet::from([(1,2)]);for p in {source}{{let x=*p;}}}}");
        assert!(execute(&src).is_err());
    }
}

#[test]
fn empty_queries_infer_the_tuple_width_without_insertion() {
    for query in [
        "s.contains(&(1,2))",
        "s.get(&(1,2))",
        "s.remove(&(1,2))",
        "s.range((1,2)..).next()",
        "s.range(..(1,2)).next_back()",
    ] {
        let body = format!(
            r#"let mut s=BTreeSet::new();let missing={query};println!("{{:?}}",s.pop_first().unwrap_or_default());"#
        );
        assert_eq!(run(&body), ["(0, 0)"], "{query}");
    }
    assert_eq!(
        run(r#"let s=BTreeSet::new();println!("{}",s.contains(&(1,2)));"#),
        ["false"]
    );
    assert!(execute("use std::collections::BTreeSet;fn main(){let mut s=BTreeSet::new();s.contains(&(1,2));s.insert(3);}").is_err());
}
