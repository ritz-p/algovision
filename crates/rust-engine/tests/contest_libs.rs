use algovision_trace::Action;
use rust_engine::execute;
fn output(src: &str) -> Vec<String> {
    execute(src)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn groups() {
    let src = r#"use petgraph::unionfind::UnionFind;fn main(){let mut d=UnionFind::new(4);d.union(0,1);d.union(2,3);println!("{}",d.equiv(0,2));d.union(1,3);println!("{} {} {}",d.equiv(0,2),d.find(0)==d.find(2),d.union(0,3));}"#;
    assert_eq!(output(src), ["false", "true true false"]);
    assert!(execute(&src.replace("new(4)", "new(3)")).is_err());
}
#[test]
fn mint() {
    let src = r#"use ac_library::modint::ModInt998244353 as Mint;fn main(){let a=Mint::new(3);let r=Mint::new(10).pow(1);let one=Mint::new(1);println!("{}",a*(r.pow(3)-one)/(r-one));let mut b=Mint::new(-1);b+=one;println!("{}",b.val());}"#;
    assert_eq!(output(src), ["333", "0"]);
    assert!(execute(&src.replace("(r-one)", "(one-one)")).is_err());
}

#[test]
fn inverse() {
    assert_eq!(
        output(
            r#"use ac_library::ModInt998244353;fn main(){let x=ModInt998244353::new(2);let y=x.inv()*x;println!("{} {}",y.val(),(-x).val());}"#
        ),
        ["1 998244351"]
    );
}

#[test]
fn directions() {
    let src = r#"use petgraph::unionfind::UnionFind;fn main(){let x=0usize;let mut d=UnionFind::new(3);for &(dx,dy) in [(1,0),(!0,0),(0,1),(0,!0)].iter(){let p=x.wrapping_add(dx);let q=x.wrapping_add(dy);if p<2&&q<2{d.union(0,p+q);}}println!("{} {} {}",d.equiv(0,1),!0u8,127i8.wrapping_add(1));}"#;
    assert_eq!(output(src), ["true 255 -128"]);
}

#[test]
fn expression_shapes() {
    assert_eq!(
        output(
            r#"use ac_library::ModInt998244353 as Mint; fn main(){let a=Mint::new(1);let b=-(if true{a}else{a});println!("{} {} {}",b, (if true {b} else{a}).pow(3).val(),(-b).val());}"#
        ),
        ["998244352 998244352 1"]
    );
    assert_eq!(
        output(
            r#"fn main(){for &(x,_) in [(255u8,0u8),(255,1)].iter(){println!("{}",x.wrapping_add(1));}}"#
        ),
        ["0", "0"]
    );
}

#[test]
fn residues_keep_u32_width() {
    let src = r#"use ac_library::ModInt998244353 as Mint;fn main(){
    let x=Mint::new(1).val();
    println!("{} {} {}",!Mint::new(1).val(),x.wrapping_sub(2),x.saturating_add(4294967295u32));
    }"#;
    assert_eq!(output(src), ["4294967294 4294967295 4294967295"]);
}

#[test]
fn record_methods_coexist_with_modint() {
    let src = r#"use ac_library::ModInt998244353 as Mint;
    struct S{x:i32}
    impl S{
        fn val(&self)->i32{self.x}
        fn inv(&self)->i32{-self.x}
    }
    fn main(){let s=S{x:1};let a=Mint::new(1);
        println!("{} {} {} {} {}",s.val(),s.inv(),!s.val(),!a.val(),a.inv().val());
    }"#;
    assert_eq!(output(src), ["1 -1 -2 4294967294 1"]);
}
