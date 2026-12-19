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
fn enum_skip() {
    check(
        r#"let a=vec!['a','b','c'];for (i,c) in a.iter().enumerate().skip(1).take(1){println!("{} {}",i,c);}"#,
        "1 b",
    )
}
#[test]
fn joins() {
    check(
        r#"let a=vec![2,3,4];println!("{}",a.iter().skip(1).map(|v|v+1).join(","));"#,
        "4,5",
    )
}
#[test]
fn ranges() {
    check(
        r#"let v=(1..=4).filter(|x|*x%2==0).map(|x|x*3).collect_vec();println!("{:?}",v);"#,
        "[6, 12]",
    )
}
#[test]
fn flat() {
    check(
        r#"let a=vec![vec![2,3];2];println!("{} {}",a.iter().flatten().min().unwrap(),a.iter().flatten().copied().sum::<i64>());"#,
        "2 10",
    )
}
#[test]
fn unique() {
    check(
        r#"let a=vec![3,1,3];println!("{} {}",a.iter().unique().count(),a.iter().map(|x|x+1).sorted().dedup().join(","));"#,
        "2 2,4",
    )
}
#[test]
fn counts() {
    check(
        r#"let a=vec![2,1,2];let m=a.iter().counts();println!("{}",m[&2]);let mut n=0;for (_,k) in a.iter().counts(){n+=k;}println!("{}",n);"#,
        "23",
    )
}
#[test]
fn perms() {
    check(
        r#"let a=vec!['a','a','b'];println!("{}",a.iter().permutations(3).unique().count());for (i,p) in a.iter().permutations(3).unique().enumerate(){if i==1{println!("{}",p.into_iter().collect::<String>());}}"#,
        "3aba",
    )
}
#[test]
fn chars() {
    check(
        r#"let a="猫ab".chars().collect_vec();println!("{}",a[0]);for v in "abc".chars().permutations(2){println!("{}",v.iter().collect::<String>());break;}"#,
        "猫ab",
    )
}
#[test]
fn bounds() {
    check(
        r#"let a=vec![1,2,2,5];println!("{} {}",a.lower_bound(&2),a.upper_bound(&2));"#,
        "1 3",
    )
}

#[test]
fn string_join() {
    check(
        r#"let a=vec![2,3];println!("{}",a.iter().map(|x|format!("({x})")).join("|"));"#,
        "(2)|(3)",
    )
}
#[test]
fn tuples() {
    check(
        r#"let a=vec![(1,2),(3,2),(4,5)];let v=a.iter().filter(|(_,n)|*n==2).collect_vec();println!("{}",v.len());"#,
        "2",
    )
}
#[test]
fn split_chain() {
    check(
        r#"let mut a=vec!['a','b'];let t:String=a.split_off(1).to_owned().into_iter().collect();println!("{t}");"#,
        "b",
    )
}

#[test]
fn borrowed_adapters() {
    check(
        r#"let a=vec![2,1,2];for &x in a.iter().unique(){print!("{x}");}for x in a.iter().sorted(){print!("{}",*x);}for &x in a.iter().dedup(){print!("{x}");}"#,
        "21122212",
    );
    check(
        r#"let a=vec![vec![1,2];2];for &x in a.iter().flatten(){print!("{x}");}"#,
        "1212",
    );
}
#[test]
fn width() {
    check(
        r#"let a=(254u8..=255u8).map(|x|x.saturating_add(1)).collect_vec();println!("{:?}",a);"#,
        "[255, 255]",
    );
}
#[test]
fn lazy() {
    check(
        r#"let a=vec![1,2,3];for _ in a.iter().map(|x| { print!("{x}"); *x }).unique(){break;}"#,
        "1",
    );
    check(
        r#"let a=vec![1,0];for x in a.iter().map(|x| 1 / *x).dedup(){print!("{x}");break;}"#,
        "1",
    );
}

#[test]
fn chars_lazy() {
    check(
        r#"for c in "猫a猫".chars().unique(){print!("{c}");}for c in "aabb".chars().dedup(){print!("{c}");}"#,
        "猫aab",
    )
}
#[test]
fn join_order() {
    check(
        r#"fn sep()->String{print!("S");String::from(",")} let a=vec![1,2];let out=a.iter().map(|x|{print!("{x}");*x}).unique().join(sep());println!("{out}");"#,
        "S121,2",
    );
    check(
        r#"fn sep()->String{print!("S");String::from(",")} let a=vec![1,2];let out=a.iter().map(|x|{print!("{x}");*x}).sorted().join(sep());println!("{out}");"#,
        "12S1,2",
    );
}

#[test]
fn typed_adapters_keep_width() {
    check(
        r#"let a=vec![vec![255u8]];let v=a.iter().flatten().map(|x|x.saturating_add(1)).collect_vec();println!("{:?}",v);"#,
        "[255]",
    );
    check(
        r#"let a=vec![255u8];let v=a.iter().copied().unique().sorted().dedup().collect_vec();println!("{}",v[0].saturating_add(1));for x in a.iter().unique(){println!("{}",x.saturating_add(1));}"#,
        "255255",
    );
}

#[test]
fn counts_preserves_key_ownership() {
    check(
        r#"let a=vec![3,3];for (key,mut n) in a.iter().counts(){n+=1;println!("{} {}",*key,n);}let m=a.iter().filter(|x|**x>0).counts();for (key,n) in m {println!("{} {}",*key,n);}"#,
        "3 33 2",
    );
    check(
        r#"let a=vec![3,3];for (&key,n) in a.iter().counts(){println!("{} {}",key,n);}for (mut key,n) in a.iter().copied().counts(){key+=1;println!("{} {}",key,n);}"#,
        "3 24 2",
    );
}

#[test]
fn filtered_tuples_keep_borrowed_fields() {
    check(
        r#"let a=vec![(1,2),(3,4)];let v=a.iter().filter(|_|true).collect_vec();for (x,_) in v {print!("{}",*x);}"#,
        "13",
    );
    check(
        r#"let a=vec![(1,2,3)];let v=a.iter().filter(|_|true).collect_vec();for &(x,_,z) in v {print!("{}{}",x,z);}"#,
        "13",
    );
}
#[test]
fn borrowed_character_permutations() {
    check(
        r#"let a=vec!['猫'];for p in a.iter().permutations(1){print!("{}",*p[0]);for c in p {print!("{}",*c);}}"#,
        "猫猫",
    );
    check(
        r#"let a=vec!['a'];for p in a.iter().copied().permutations(1){for mut c in p {c='b';print!("{}",c);}}"#,
        "b",
    );
    check(
        r#"let a=vec!['c'];let v=a.iter().sorted().collect_vec();for x in v {print!("{}",*x);}"#,
        "c",
    );
}

#[test]
fn counts_and_permutations_preserve_integer_types() {
    check(
        r#"let a=vec![255u8];for (key,n) in a.iter().counts(){print!("{} {}",key.saturating_add(1),n.saturating_add(255));}"#,
        "255 256",
    );
    check(
        r#"let a=vec![255u8];let m=a.iter().copied().counts();for (key,n) in m {print!("{} {}",key.saturating_add(1),n.saturating_add(255));}"#,
        "255 256",
    );
    check(
        r#"let a=vec![255u8];let m=a.iter().counts();for (&key,n) in m{print!("{} {}",key.saturating_add(1),n.saturating_add(255));}"#,
        "255 256",
    );
    check(
        r#"let a=vec![255u8];for p in a.iter().permutations(1) {print!("{}",p[0].saturating_add(1));}"#,
        "255",
    );
}

#[test]
fn mapped_width_survives_closure_scope() {
    for op in ["unique", "dedup", "sorted"] {
        check(
            &format!(
                r#"let x=3u64; let a=vec![255u8];for x in a.iter().map(|x| x.saturating_add(0)).{op}(){{print!("{{}}",x.saturating_add(1));}}"#
            ),
            "255",
        );
        check(
            &format!(
                r#"let a=vec![255u8];for x in a.iter().map(|x| x).{op}(){{print!("{{}}",(*x).saturating_add(1));}}"#
            ),
            "255",
        );
    }
    check(
        r#"let a=vec![255u8];for (key,_) in a.iter().map(|x| x.saturating_add(0)).counts(){print!("{}",key.saturating_add(1));}"#,
        "255",
    );
}

#[test]
fn block_map_can_return_a_reference() {
    check(
        r#"let a=vec![255u8];for x in a.iter().map(|x| {x}).unique(){print!("{}",(*x).saturating_add(1));}"#,
        "255",
    );
    check(
        r#"let a=vec![1];for x in a.iter().map(|x| {return x;}).sorted(){print!("{}",*x);}"#,
        "1",
    );
}
#[test]
fn short_circuit_large_ranges() {
    assert!(
        execute("fn main(){let a=(0..1_000_000).skip(999_999).take(1).collect_vec();}").is_err()
    );
    check(
        r#"let a=(0..1_000_000).map(|x|x).take(1).collect_vec();print!("{:?}",a);"#,
        "[0]",
    );
    check(
        r#"let a=(0..1_000_000).take(2).map(|x|x+1).collect_vec();print!("{:?}",a);"#,
        "[1, 2]",
    );
    check(
        r#"let a=(0..1_000_000).rev().take_while(|x|*x>999997).collect_vec();print!("{:?}",a);"#,
        "[999999, 999998]",
    );
    check(
        r#"let mut n=0;let a=(0..1_000_000).map(|x|{n+=1;x}).take(0).collect_vec();print!("{}",n);"#,
        "0",
    );
    assert!(execute("fn main(){let a=(0..1_000_000).map(|x|x).collect_vec();}").is_err());
}
