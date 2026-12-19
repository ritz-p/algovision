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
fn strings_and_chars() {
    check(
        r#"fn main(){
 let c='Ä';let a=c.is_uppercase();let b='a'.to_ascii_uppercase();
 let d=c.to_lowercase().next().unwrap();let t="nana".replace("na","nya");
 let s=match t.as_str() {"x"|"nyanya"=>1,_=>0};
 println!("{a} {b} {d} {t} {s}");
 }"#,
        "true A ä nyanya 1\n",
    );
}
#[test]
fn integer_widths() {
    check(
        r#"fn main(){
 let n=2usize;let b:i8=-1;let a=3u8;
 let p=a.checked_pow(6).unwrap_or(7);
 println!("{} {} {p} {} {} {}",n.saturating_sub(4),b.count_ones(),2u32.checked_pow(4).unwrap(),255u8.saturating_add(1),3i32.saturating_sub(5));
 }"#,
        "0 8 7 16 255 -2\n",
    );
}
#[test]
fn formatting_and_parse() {
    check(
        r#"fn main(){
 let v="255".parse::<u8>();let bad="256".parse::<u8>();
 let n=if let Ok(x)=v {x}else{0};
 let f=format!("{n:08b} {n:o} {:0>3} {:0>4} {:04}",7,"b",-2);
 println!("{f} {}",bad.is_err());
 }"#,
        "11111111 377 007 000b -002 true\n",
    );
}
#[test]
fn diagnostic_and_limits() {
    assert!(execute("fn main(){let x=7.unknown();}")
        .unwrap_err()
        .message
        .contains("unknown"));
    assert!(execute("fn main(){let x=format!(\"{:01025b}\",1);}").is_err());
}

// Compile the same expressions with rustc as an independent reference.
#[test]
fn compare_native_scalar_results() {
    macro_rules! same {
        ($expr:expr) => {{
            let source = concat!("fn main(){println!(\"{}\",", stringify!($expr), ");}");
            check(source, &format!("{}\n", $expr));
        }};
    }
    same!(2usize.saturating_sub(3));
    same!(3i8.saturating_sub(5));
    same!((-1i16).count_ones());
    same!('猫'.is_uppercase());
    same!("banana".replace("na", "nya"));
    same!(format!("{:03b}", 5));
    same!(format!("{:o}", 9));
    same!(format!("{:0>3}", 7));
    same!(format!("{:b}", -2i8));
    same!("123".parse::<usize>().unwrap());
    same!(3u8.checked_pow(6).unwrap_or(9));
}

#[test]
fn wrappers_preserve_integer_width() {
    check(
        r#"fn main(){
  let ok:Result<u8,_>="255".parse();
  let bad:Result<u8,_>="256".parse();
  let a=255u8.checked_pow(1).unwrap_or_default().saturating_add(1);
  let b=ok.unwrap().saturating_add(1);
  let c:Result<i8,_>="-1".parse();
  println!("{a} {b} {} {:b}",bad.is_err(),c.unwrap_or_default());
 }"#,
        "255 255 true 11111111\n",
    );
}

#[test]
fn parse_fallback_and_euclidean_width() {
    check(
        r#"fn main(){
 let a:u8="256".parse().unwrap_or_default();
 let b:i8="-129".parse().unwrap_or(5);
 let c:u8="255".parse().ok().unwrap_or(0);
 println!("{a} {b} {c}");
 }"#,
        "0 5 255\n",
    );
    check(
        r#"fn main(){
 let a=255u8.div_euclid(1).saturating_add(1);
 let b=(-1i8).div_euclid(1).count_ones();
 let c=254u8.rem_euclid(255).saturating_add(2);
 println!("{a} {b} {c}");
 }"#,
        "255 8 255\n",
    );
    assert!(execute("fn main(){let x=(-128i8).rem_euclid(-1);}").is_err());
}

#[test]
fn widths_in_patterns_and_arguments() {
    check(
        r#"fn inc(n:u8)->u8{n.saturating_add(1)}
 fn main(){
 let a=match "255".parse::<u8>(){Ok(x)=>x.saturating_add(1),Err(_)=>0};
 let b=1u8.saturating_add("256".parse().unwrap_or_default());
 let c=3u8.checked_pow("4294967296".parse().unwrap_or(1)).unwrap();
 let d=inc("256".parse().unwrap_or(254)).saturating_add(1);
 let e="256".parse().unwrap_or(5u8);
 let mut f:i8=1;
 f="128".parse().unwrap_or(-1);
 println!("{a} {b} {c} {d} {e} {}",f.count_ones());
 if let Some(v)=Some(255u8){println!("{}",v.saturating_add(1));}
 }"#,
        "255 1 3 255 5 8\n255\n",
    );
}

#[test]
fn function_and_branch_results() {
    check(
        r#"fn get()->u8{"256".parse().unwrap_or_default()}
fn early(ok:bool)->i8{if ok{return "-129".parse().unwrap_or(-1);}0}
fn main(){
 let n=if true{255u8}else{0u8};
 let k=match "255".parse::<u8>(){Ok(v)=>v,Err(_)=>0};
 let m=if false{0}else{let v=-1i8;v};
 let a=[255u8,0];
 println!("{} {} {} {} {} {}",get(),early(true).count_ones(),n.saturating_add(1),k.saturating_add(1),m.count_ones(),a[0].saturating_add(1));
}"#,
        "0 8 255 255 8 255\n",
    );
}

#[test]
fn input_elements_and_bindings() {
    let src = r#"fn main(){input!{a:[u8;1],b:[[i8;1];1]}
println!("{} {}",a[0].saturating_add(1),b[0][0].count_ones());}"#;
    let events = rust_engine::execute_with_input(src, "255 -1").unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="255 8")));
    assert_eq!(
        run_profile(src, "255 -1", Default::default())
            .unwrap()
            .output,
        "255 8\n"
    );
    check(
        r#"fn main(){
let a=[255u8];for x in a{println!("{}",x.saturating_add(1));}
let b=vec![-1i8];for &x in &b{println!("{}",x.count_ones());}
for x in b.iter(){println!("{}",x.count_ones());}
let z=a.iter().map(|&x|x.saturating_add(1)).sum::<u8>();println!("{z}");
}"#,
        "255\n8\n8\n255\n",
    );
}
#[test]
fn err_has_its_own_type() {
    check(
        r#"fn f()->Result<u8,i16>{Err("256".parse().unwrap_or_default())}
fn main(){
 let r:Result<u8,i16>=Err("256".parse().unwrap_or_default());
 let n:Result<u8,i8>=Err("-1".parse().unwrap_or_default());
 println!("{} {} {}",r.unwrap_err(),f().unwrap_err(),n.unwrap_err().count_ones());
 if let Err(x)=n{println!("{}",x.count_ones());}
}"#,
        "256 256 8\n8\n",
    );
}

#[test]
fn typed_collections_and_shifts() {
    check(
        r#"fn main(){
 let a:[u8;1]=["256".parse().unwrap_or_default()];
 let b:Vec<i8>=vec!["128".parse().unwrap_or(-1);2];

 let n=1<<8u8;
 let k:i16="256".parse().unwrap_or_default()+1;
 println!("{} {} {:b} {}",a[0],b[0].count_ones(),n,k);
}"#,
        "0 8 100000000 257\n",
    );
    check(
        r#"fn main(){
 let a=[0];let b=a.iter().map(|_|255u8).collect::<Vec<u8>>();
 let c=a.iter().map(|_|"256".parse().unwrap_or_default()).collect::<Vec<u8>>();
 let d=a.iter().map(|_|-1i8).collect::<Vec<_>>();
 println!("{} {} {}",b[0].saturating_add(1),c[0],d[0].count_ones());
}"#,
        "255 0 8\n",
    );
}

#[test]
fn missing_payload_fallback_uses_its_declared_type() {
    check(
        r#"fn main(){
 let n:u8=None.unwrap_or("256".parse().unwrap_or_default());
 let k:Option<i8>=None;
 let m=k.unwrap_or("128".parse().unwrap_or(-1));
 let x:Result<u8,i8>=None.ok_or("128".parse().unwrap_or(-1));
 println!("{} {} {}",n,m.count_ones(),x.unwrap_err().count_ones());
 }"#,
        "0 8 8\n",
    );
}

#[test]
fn widths_of_bytes_constants_and_converted_options() {
    check(
        r#"const MAX:u8=255;
fn main(){
 let b=b'\xff';let r=Some(255u8).ok_or(-1i8);
 let err=None.ok_or(-1i8);
 let m=Some(255u8).map(|x| x.saturating_add(1));
 let a=vec![255u8];let ok=a.iter().any(|&x|x.saturating_add(1)==255);
 println!("{} {} {} {} {} {} {}",b.saturating_add(1),b'\xff'.saturating_add(1),MAX.saturating_add(1),r.unwrap().saturating_add(1),err.unwrap_err().count_ones(),m.unwrap().saturating_add(1),ok);
}"#,
        "255 255 255 255 8 255 true\n",
    );
}

#[test]
fn fold_and_reduce_keep_distinct_integer_widths() {
    check(
        r#"fn main(){
        let a=[255u8,1];
        let n=a.iter().copied().fold(0u8, |acc,x| acc.saturating_add(x));
        let k=a.iter().copied().reduce(|x,y|x.saturating_add(y)).unwrap();
        let t=a.iter().copied().fold(0u16, |acc,x| acc+x.saturating_add(1) as u16);
        let m=a.iter().map(|_|-1i8).reduce(|x,_|x).unwrap();
        println!("{} {} {} {}",n,k,t,m.count_ones());
    }"#,
        "255 255 257 8\n",
    );
}
#[test]
fn transforms_apply_expected_result_width_before_parsing() {
    check(
        r#"fn main(){
        let r:Option<u8>=Some(0).map(|_|"256".parse().unwrap_or_default());
        let q:Result<u8,i64>=Ok(0).map(|_|"256".parse().unwrap_or_default());
        let s:Result<u16,u8>=Err(0).map_err(|_|"256".parse().unwrap_or_default());
        let t:Option<u8>=Some(1).and_then(|_|"256".parse().ok());
        println!("{} {} {} {}",r.unwrap(),q.unwrap(),s.unwrap_err(),t.is_none());
    }"#,
        "0 0 0 true\n",
    );
}

#[test]
fn array_type_is_known_before_evaluating_elements() {
    check(
        r#"fn main(){
        let a=["256".parse().unwrap_or_default(),0u8];
        let limit=127i8;
        let v=vec!["128".parse().unwrap_or_default(),limit];
        let rows=[["256".parse().unwrap_or_default()],[1u8]];
        println!("{} {} {}",a[0],v[0],rows[0][0]);
    }"#,
        "0 0 0\n",
    );
}
#[test]
fn error_projections_receive_the_expected_payload_type() {
    check(
        r#"fn main(){
        let empty:Option<i32>=None;
        let x:u8=empty.ok_or("256".parse().unwrap_or_default()).unwrap_err();
        let y:Option<i8>=empty.ok_or("128".parse().unwrap_or_default()).err();
        let z:u16=empty.ok_or("256".parse().unwrap_or_default()).unwrap_err();
        println!("{} {} {}",x,y.unwrap(),z);
    }"#,
        "0 0 256\n",
    );
}

#[test]
fn vector_returns_constrain_parsing_before_collection() {
    check(
        r#"fn values()->Vec<u8>{vec!["256".parse().unwrap_or_default()]}
        fn early()->Vec<i8>{return vec!["128".parse().unwrap_or(-1);2];}
        fn main(){let a=values();let b=early();println!("{} {} {}",a[0],b[1],b[0].count_ones());}"#,
        "0 -1 8\n",
    );
}
#[test]
fn extrema_retain_mapping_parameter_widths() {
    check(
        r#"fn main(){
        let a=[255u8];let n=a.iter().map(|&x|x).min().unwrap();
        let b=[-1i8];let m=b.iter().filter_map(|&x|Some(x)).max().unwrap();
        println!("{} {}",n.saturating_add(1),m.count_ones());
    }"#,
        "255 8\n",
    );
}

#[test]
fn infer_width_from_unselected_branches_without_running_them() {
    check(
        r#"fn main(){
        let n=if true {"256".parse().unwrap_or_default()}else{0u8};
        let k=match 1 {1=>"128".parse().unwrap_or_default(),_=>{println!("skipped");0i8}};
        let m=if false {0u16} else if true {"65536".parse().unwrap_or_default()} else {0};
        println!("{n} {k} {m}");
    }"#,
        "0 0 0\n",
    );
}
#[test]
fn scalar_extrema_constrain_both_inputs_and_output() {
    check(
        r#"fn main(){
        let n=255.min(255u8).saturating_add(1);
        let m=(-1).max(-2i8).count_ones();
        let a="256".parse().unwrap_or_default().min(1u8);
        let b=1u8.max("256".parse().unwrap_or_default());
        let c=254.saturating_add(1u8).saturating_add(1);
        println!("{n} {m} {a} {b} {c}");
    }"#,
        "255 8 0 1 255\n",
    );
}

#[test]
fn tuple_fields_keep_separate_widths_through_destructuring() {
    check(
        r#"fn main(){
        let (x,)=(255u8,);
        let pair=(-1i8,x);
        let (x,y)=pair;
        let (a,b):(u8,i16)=("256".parse().unwrap_or_default(),-1);
        println!("{} {} {} {} {}",x.count_ones(),y.saturating_add(1),pair.0.count_ones(),a,b.count_ones());
    }"#,
        "8 255 8 0 16\n",
    );
}
#[test]
fn vector_mutations_constrain_inferred_element_parses() {
    check(
        r#"use std::collections::VecDeque;
    fn main(){
        let mut a:Vec<u8>=vec![];a.push("256".parse().unwrap_or_default());a.insert(0,"257".parse().unwrap_or_default());
        let mut v=vec![];v.push(-1i8);v.push("128".parse().unwrap_or_default());
        let mut q:VecDeque<u8>=VecDeque::new();q.push_back("256".parse().unwrap_or_default());
        println!("{} {} {} {} {}",a[0],a[1],v[0].count_ones(),v[1],q.pop_front().unwrap());
    }"#,
        "0 0 8 0 0\n",
    );
}

#[test]
fn local_closure_parameters_and_capture_widths() {
    check(
        r#"fn main(){
        let x=255u8;let f=|n:u8|->u8{x.saturating_add(n)};
        let h=|z:i8|z;let k=|v:u8|v;
        let y=f(1);let z=h(-1);let a=k("256".parse().unwrap_or_default());
        println!("{} {} {}",y.saturating_add(1),z.count_ones(),a);
    }"#,
        "255 8 0\n",
    );
}

#[test]
fn captures_retain_error_and_tuple_widths_after_shadowing() {
    check(
        r#"fn main(){
        let r:Result<u8,i8>=Err(-1);let pair=(-1i16,255u8);
        let f=||r.unwrap_err().count_ones();
        let g=||{let (a,b)=pair;println!("{} {}",a.count_ones(),b.saturating_add(1));};
        let r:Result<u8,i64>=Err(-1);let pair=(0i64,0u64);
        let h=|z:Result<u8,i8>|z.unwrap_err().count_ones();
        let make=||->Result<u8,i8>{Err(-1)};
        println!("{} {} {}",f(),h(Err(-1)),make().unwrap_err().count_ones());
        g();
    }"#,
        "8 8 8\n16 255\n",
    );
}

#[test]
fn tuple_return_and_argument_hints_reach_each_element() {
    check(
        r#"fn value()->(u8,){("256".parse().unwrap_or_default(),)}
    fn pair()->(i8,u16){return ("128".parse().unwrap_or(-1),"256".parse().unwrap_or_default());}
    fn first(p:(u8,))->u8{p.0}
    fn main(){
        let (v,)=value();let (a,b)=pair();
        let x=first(("256".parse().unwrap_or_default(),));
        let f=||->(u8,){("256".parse().unwrap_or_default(),)};
        let (y,)=f();
        println!("{} {} {} {} {}",v,a.count_ones(),b,x,y);
    }"#,
        "0 8 256 0 0\n",
    );
}

#[test]
fn record_fields_use_independent_declared_widths() {
    check(
        r#"struct S{ x:u8,y:i8 }
        impl S{fn inc(&self)->u8{self.x.saturating_add(1)}}
        fn main(){
            let mut s=S{y:-1,x:255};
            println!("{} {} {:b} {}",s.x.saturating_add(1),s.y.count_ones(),s.y,s.inc());
            s.x="256".parse().unwrap_or_default();
            let rows=vec![S{x:"256".parse().unwrap_or_default(),y:-1}];
            println!("{} {} {}",s.x,rows[0].x,rows[0].y.count_ones());
        }"#,
        "255 8 11111111 255\n0 0 8\n",
    );
}
