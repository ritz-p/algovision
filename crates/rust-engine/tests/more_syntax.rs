use algovision_trace::Action;
use rust_engine::execute;
fn check(src: &str, expected: &str) {
    let events = execute(src).unwrap_or_else(|e| panic!("{src} {e:?}"));
    let out = events
        .into_iter()
        .filter_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .collect::<String>();
    assert_eq!(out, expected, "{src}");
}
#[test]
fn more_syntax_1() {
    check(
        r##"fn main(){let a=vec![1];let b=vec![2];for (x,y) in a.iter().zip(b.iter()){println!("{}",*x.min(y));}}"##,
        "1",
    );
}
#[test]
fn more_syntax_2() {
    check(
        r##"fn main(){let mut s="".to_string();s+=&3.to_string();println!("{}",s);}"##,
        "3",
    );
}
#[test]
fn more_syntax_3() {
    check(
        r##"fn main(){let a=('a'..='z').collect::<Vec<char>>();println!("{}",a[25]);}"##,
        "z",
    );
}
#[test]
fn more_syntax_4() {
    check(
        r##"fn main(){let a="10".to_string();println!("{}",usize::from_str_radix(&a,2).unwrap());}"##,
        "2",
    );
}
#[test]
fn more_syntax_5() {
    check(
        r##"fn main(){println!("{}",char::from_digit(10,16).unwrap());}"##,
        "a",
    );
}
#[test]
fn more_syntax_6() {
    check(
        r##"fn main(){let mut s=0;for i in (1..6).step_by(2){s+=i;}println!("{}",s);}"##,
        "9",
    );
}
#[test]
fn more_syntax_7() {
    check(
        r##"fn main(){for i in 1..{if i==3{println!("{}",i);break;}}}"##,
        "3",
    );
}
#[test]
fn more_syntax_8() {
    check(
        r##"fn main(){let a=vec![1,3];let i=a.binary_search(&2).unwrap_or_else(|i|i);println!("{}",i);}"##,
        "1",
    );
}
#[test]
fn more_syntax_9() {
    check(
        r##"struct S{x:usize}impl S{fn new(x:usize)->Self{Self{x}}}fn main(){let s=S::new(3);println!("{}",s.x);}"##,
        "3",
    );
}
#[test]
fn more_syntax_10() {
    check(
        r##"fn main(){const INF:usize=std::usize::MAX;let x={let mut y=3;y+=1;y};println!("{} {}",x,x<INF);}"##,
        "4 true",
    );
}
#[test]
fn more_syntax_11() {
    check(
        r##"fn rotate(v:Vec<usize>)->Vec<usize>{v} fn main(){let mut v=vec![2];v=rotate(v);println!("{}",v[0]);}"##,
        "2",
    );
}
#[test]
fn more_syntax_12() {
    check(
        r##"fn main(){let a=vec![5];let m=3;for e in &a{println!("{}",e.min(&m));}}"##,
        "3",
    );
}
#[test]
fn more_syntax_13() {
    check(
        r##"use std::collections::HashMap;fn main(){let mut map=HashMap::new();map.insert(1,3);if let Some(&left)=map.get(&1){println!("{}",left);}}"##,
        "3",
    );
}
#[test]
fn more_syntax_14() {
    check(
        r##"fn main(){let c='ß';println!("{}",c.to_uppercase());}"##,
        "SS",
    );
}
#[test]
fn more_syntax_15() {
    check(
        r##"struct U{p:Vec<usize>,s:Vec<usize>}impl U{fn new(n:usize)->Self{Self{p:vec![1;n],s:vec![0;n]}}fn get(&self,i:usize)->usize{self.p[i]+self.s[i]}} fn main(){let u=U::new(2);println!("{}",u.get(1));}"##,
        "1",
    );
}
#[test]
fn more_syntax_16() {
    check(
        r##"fn main(){let mut s=String::new();for c in 'a'..='c'{s.push(c);}println!("{}",s);}"##,
        "abc",
    );
}

#[test]
fn discard_and_split() {
    let events=rust_engine::execute_with_input(r#"use proconio::input;fn main(){input!{_:usize,_:usize,(a,mut b):(usize,usize)} b+=a;println!("{}",b);}"#,"99 42 3 4").unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(&e.action,Action::Output{text} if text=="7")));
}
#[test]
fn invalid_arguments() {
    for code in [
        "fn main(){for _ in (1..3).step_by(0){}}",
        "fn main(){let a=usize::from_str_radix(\"1\",1).unwrap();}",
        "fn main(){let a=char::from_digit(2,2).unwrap();}",
    ] {
        assert!(execute(code).is_err());
    }
}

#[test]
fn rotate_into_same_grid() {
    check(
        r#"fn rot(a:Vec<Vec<char>>)->Vec<Vec<char>>{let mut b=vec![vec![];2];for i in 0..2{for j in 0..2{b[i].push(a[1-j][i]);}}b}fn main(){let mut a=vec![vec!['x','y'],vec!['a','b']];a=rot(a);println!("{} {}",a[0][0],a==a);}"#,
        "a true",
    );
}
#[test]
fn cloned_reference() {
    check(
        r#"use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert(1,5);if let Some(x)=m.get(&1){let y=x.clone();println!("{}",y);}}"#,
        "5",
    );
}
#[test]
fn associated_static() {
    check(
        r#"struct S{x:usize}impl S{fn double(n:usize)->usize{n*2}}fn main(){println!("{}",S::double(3));}"#,
        "6",
    );
}

#[test]
fn named_range_and_duplicate_argument() {
    check(
        r#"struct F{x:usize,y:usize}impl F{fn new(n:usize)->Self{Self{x:n,y:n}}}fn main(){let n=8;let f=F::new(2);let mut t=0;for i in (1..).step_by(3){t+=i;if i>=4{break;}}println!("{} {} {}",n,t,f.x+f.y);}"#,
        "8 5 4",
    );
}

#[test]
fn typed_constants_and_range_string() {
    check(
        r#"fn main(){const X:u8=255;let s:String=('a'..='c').collect();println!("{} {}",X.wrapping_add(1),s);}"#,
        "0 abc",
    );
    check(
        r#"fn from_digit(x:i32)->i32{x+1}fn main(){println!("{}",from_digit(2));}"#,
        "3",
    );
    check(
        r#"fn main(){let from_digit=|x|x+2;println!("{}",from_digit(2));}"#,
        "4",
    );
}
#[test]
fn nested_shadow_and_static_calls() {
    check(
        r#"struct S{x:usize}impl S{fn double(n:usize)->usize{n*2}fn new(n:usize)->Self{let mut x=0;for _ in 0..n{let n=1;x+=n;}Self{x:S::double(x)}}}fn main(){let s=S::new(3);println!("{}",s.x);}"#,
        "6",
    );
}

#[test]
fn static_self_radix_and_forward_constants() {
    check(
        r#"struct S{x:usize}impl S{fn run(x:usize)->usize{Self::double(x)}fn double(x:usize)->usize{x*2}}fn main(){println!("{}",S::run(3));}"#,
        "6",
    );
    check(
        r#"const A:usize=9;fn main(){const B:usize=A;const A:usize=1;let x=u8::from_str_radix("ff",16).unwrap();println!("{} {}",B,x.wrapping_add(1));}"#,
        "1 0",
    );
    assert!(execute("fn main(){const A:usize=B;const B:usize=A;}").is_err());
}
#[test]
fn block_origin() {
    let ev = execute("fn main(){let x=1;let y=2;let b={vec![x,y]};let z=b[0];}").unwrap();
    let b = ev
        .iter()
        .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="b"))
        .unwrap();
    let c = &b.flow.as_ref().unwrap().data.cells;
    assert_eq!(c[0].len(), 1);
    assert_ne!(c[0], c[1]);
}

#[test]
fn nested_constant_scope() {
    check(
        r#"const N:usize=9;fn outside()->usize{N} fn main(){const N:usize=3;fn f()->usize{N}println!("{} {}",f(),outside());}"#,
        "3 9",
    );
    check(
        r#"fn main(){const N:usize=3;fn f()->usize{N} {const N:usize=7;println!("{}",f());}}"#,
        "3",
    );
}
#[test]
fn receiver_calls_static() {
    check(
        r#"struct S{x:usize}impl S{fn double(n:usize)->usize{n*2}fn run(&self)->usize{Self::double(self.x)}}fn main(){let s=S{x:3};println!("{}",s.run());}"#,
        "6",
    );
}
#[test]
fn stepped_range_order() {
    check(
        r#"fn main(){for i in (0..6).step_by(2).rev(){println!("{}",i);}}"#,
        "420",
    );
    check(
        r#"fn main(){for i in ((0..6).rev().step_by(2)){println!("{}",i);}}"#,
        "531",
    );
    check(
        r#"fn main(){let a=(2..=8).step_by(2).rev().step_by(2).collect::<Vec<_>>();println!("{:?}",a);}"#,
        "[8, 4]",
    );
    assert!(execute("fn main(){for i in (0..0).step_by(0).rev(){} }").is_err());
}
#[test]
fn append_through_ref() {
    check(
        r#"fn append(s:&mut String){*s+="!";}fn main(){let mut s=String::from("a");append(&mut s);println!("{}",s);}"#,
        "a!",
    );
    assert!(execute(
        r#"fn append(s:&String){*s+="!";}fn main(){let s=String::from("a");append(&s);}"#
    )
    .is_err());
}

#[test]
fn constructor_uses_definition_scope() {
    check(
        r#"const N:usize=2;struct S{x:usize}impl S{fn new()->Self{Self{x:N}}}fn main(){const N:usize=9;let s=S::new();println!("{} {}",s.x,N);}"#,
        "2 9",
    );
}
#[test]
fn min_max_on_reference_expressions() {
    check(
        r#"fn main(){let a=vec![3];let n=4;let r=a.first().unwrap().min(&n);println!("{}",*r);let z=a.first().unwrap().max(&n);println!("{}",*z);}"#,
        "34",
    );
}
#[test]
fn constants_in_char_ranges() {
    check(
        r#"const START:char='a';fn main(){for c in START..='c'{print!("{}",c);}let a=(START..'d').collect::<Vec<char>>();println!("{}",a[1]);}"#,
        "abcb",
    );
}
#[test]
fn discarded_fields_do_not_extend_next_span() {
    let events =
        rust_engine::execute_with_input("fn main(){input!{_:usize,x:usize,_:usize}}", "99 7 55")
            .unwrap_or_else(|e| panic!("{:?}", e.error));
    assert_eq!(
        events
            .iter()
            .filter_map(|e| e.input_span)
            .collect::<Vec<_>>(),
        [[3, 4]]
    );
}

#[test]
fn local_constant_shadows_parameter() {
    check(
        r#"fn f(n:usize)->usize{const n:usize=3;n}fn main(){println!("{}",f(9));}"#,
        "3",
    );
}
#[test]
fn cube_equality_respects_inner_dimensions() {
    check(
        r#"fn main(){let a=vec![vec![vec![true;2];1];0];let b=vec![vec![vec![true;1];2];0];println!("{}",a==b);}"#,
        "true",
    );
    check(
        r#"fn main(){let a=vec![vec![vec![1;2];1];1];let b=vec![vec![vec![1;1];2];1];println!("{} {} {}",a==b,a!=b,a==a);}"#,
        "false true true",
    );
}

#[test]
fn static_method_can_construct_self_literal() {
    check(
        r#"struct S{x:usize}impl S{fn value()->usize{let s=Self{x:3};s.x}}fn main(){println!("{}",S::value());}"#,
        "3",
    );
}
#[test]
fn radix_conversion_checks_runtime_bounds() {
    for (ty, number) in [
        ("i128", "-170141183460469231731687303715884105728"),
        ("u128", "18446744073709551616"),
        ("u128", "340282366920938463463374607431768211455"),
    ] {
        let src = format!(
            r#"fn main(){{let n={ty}::from_str_radix("{number}",10).unwrap();for _ in n..0{{break;}}}}"#
        );
        assert!(execute(&src)
            .unwrap_err()
            .message
            .contains("整数の実行範囲"));
    }
    check(
        r#"fn main(){println!("{}",u128::from_str_radix("ffffffffffffffff",16).unwrap());}"#,
        "18446744073709551615",
    );
}

#[test]
fn empty_matrix_and_empty_outer_vector_are_equal() {
    check(
        r#"fn main(){let a=vec![vec![1];0];let b:Vec<Vec<i32>>=vec![];let c=vec![vec![];2];println!("{} {} {}",a==b,b!=a,c==a);}"#,
        "true false false",
    );
}
#[test]
fn constructor_accepts_shared_scalar_references() {
    check(
        r#"struct S{x:usize}impl S{fn new(n:&usize)->Self{Self{x:*n}}}fn main(){let n=3;let s=S::new(&n);println!("{} {}",s.x,n);}"#,
        "3 3",
    );
}
