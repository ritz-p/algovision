use algovision_trace::Action;
use rust_engine::{execute, execute_with_input, run_profile};

fn check(src: &str, input: &str, expected: &str) {
    let events = execute_with_input(src, input).unwrap_or_else(|f| panic!("{:?}", f.error));
    let output: String = events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(format!("{text}\n")),
            _ => None,
        })
        .collect();
    assert_eq!(output, expected);
    assert_eq!(
        run_profile(src, input, Default::default()).unwrap().output,
        expected
    );
}

#[test]
fn slice_and_collect_preserve_scalars() {
    check(
        r#"fn main(){
    input!{s:Chars}
    let part=&s[1..4];
    for (i,c) in part.iter().enumerate(){println!("{} {}",i,*c);}
    let tail:String=part.iter().rev().collect();
    println!("{}{}{}",s[0],tail,s[4]);
    let copy=s[1..4].iter().copied().collect::<Vec<char>>();
    println!("{}",copy.iter().collect::<String>());
}"#,
        "a猫🦀de",
        "0 猫\n1 🦀\n2 d\nad🦀猫e\n猫🦀d\n",
    );
}
#[test]
fn convert_and_append() {
    check(
        r#"fn main(){
    let s=String::from("a猫7");
    let mut v:Vec<char>=vec![];
    v.push(s.chars().nth(1).unwrap());v.push('8');
    let x=s.chars().nth(2).unwrap();
    println!("{} {} {} {}",v.iter().collect::<String>(),x as u32-48,x.to_digit(10).unwrap(),123.to_string().len());
    println!("{} {}",s.chars().rev().collect::<String>(),s.chars().nth(5).unwrap_or('?'));
}"#,
        "",
        "猫8 7 7 3\n7猫a ?\n",
    );
    for src in [
        "let s=vec!['a'];let v=s.iter().collect::<Vec<i32>>();",
        "let mut v=vec!['a'];v.push(2);",
        "let c='a'.to_digit(37);",
    ] {
        assert!(execute(&format!("fn main(){{{src}}}")).is_err());
    }
}

#[test]
fn mutable_char_option_and_method_dispatch() {
    check(
        r#"struct Item { digit:u32 }
impl Item {fn to_digit(&self,radix:u32)->u32{self.digit%radix}}
fn main(){
    let item=Item{digit:12};
    let mut a="ab".chars().nth(0);a="ab".chars().nth(1);
    let mut b=None;b="猫".chars().nth(0);
    println!("{a:?} {} {:?} {}",b.unwrap(),"猫".chars().nth(0),item.to_digit(10));
    a=None;println!("{a:?}");
}"#,
        "",
        "Some('b') 猫 Some('猫') 2\nNone\n",
    );
    assert!(execute(r#"fn main(){let mut c="a".chars().nth(0);c=Some(2);}"#).is_err());
}

#[test]
fn empty_assignments_retain_char_type() {
    check(
        r#"fn main(){let mut v=vec![];v=vec!['a'];v=vec![];v.push('猫');v=vec!['犬'];println!("{}",v[0]);}"#,
        "",
        "犬\n",
    );
    assert!(execute("fn main(){let mut v=vec!['a'];v=vec![];v.push(1);}").is_err());
}

#[test]
fn string_collection_uses_utf8_bytes_not_array_cells() {
    let src = r#"fn main(){input!{s:String} let t=s.chars().rev().collect::<String>();let u:String=t.chars().collect();println!("{} {}",u.len(),u.chars().nth(0).unwrap());}"#;
    check(src, &"a".repeat(8193), "8193 a\n");
    check(src, &format!("{}猫", "a".repeat(32765)), "32768 猫\n");
    let vec_src = r#"fn main(){input!{s:String}let v=s.chars().collect::<Vec<char>>();println!("{}",v.len());}"#;
    check(vec_src, &"a".repeat(8192), "8192\n");
    assert!(execute_with_input(vec_src, &"a".repeat(8193)).is_err());
}

#[test]
fn annotated_character_slices_keep_their_element_type() {
    check(
        r#"fn main(){
    let s=vec!['a','猫','🦀'];
    let part:&[char]=&s[0..1];
    let tail:&[char]=&s[1..];
    println!("{} {}",part[0],tail.iter().rev().collect::<String>());
}"#,
        "",
        "a 🦀猫\n",
    );
    assert!(execute("fn main(){let s=vec!['a'];let part:&[usize]=&s[..];}").is_err());
    assert!(
        execute("fn main(){let s=vec!['a'];let mut part:&[char]=&s[..];part.push('b');}").is_err()
    );
}

#[test]
fn shared_char_slice_can_be_rebound_but_not_mutated() {
    check(
        r#"fn main(){
        let s=vec!['a','猫'];
        let mut part:&[char]=&s[..1];
        println!("{}",part.len());
        part=&s[..];println!("{} {}",part.len(),part[1]);
        let empty=&s[..0];part=empty;println!("{}",part.len());
        let mut part=vec!['a'];part.push('b');println!("{}",part[1]);
    }"#,
        "",
        "1\n2 猫\n0\nb\n",
    );
    for stmt in [
        "part[0]='x';",
        "part.reverse();",
        "part.push('x');",
        "part=vec!['x'];",
        "let mut alias=part;alias.pop();",
    ] {
        let src = format!("fn main(){{let s=vec!['a'];let mut part:&[char]=&s[..];{stmt}}}");
        assert!(execute(&src).is_err(), "{src}");
    }
    assert!(execute("fn main(){let mut a=['a'];a=['b','c'];}").is_err());
    assert!(execute("fn main(){let a=vec!['a'];let p:&[char]=&a[..];p=&a[..0];}").is_err());
}

#[test]
fn option_closures_receive_characters() {
    check(
        r#"fn main(){
        let opt="猫".chars().nth(0);
        let a="a".chars().nth(0).map(|c|c.to_string().len()).unwrap();
        let b=opt.map(|c|c).map(|c|c.to_string().len()).unwrap();
        let n="7".chars().nth(0).and_then(|c|c.to_digit(10)).unwrap();
        let d="".chars().nth(0).map(|c|c.to_string().len()).unwrap_or(0);
        println!("{a} {b} {n} {d}");
    }"#,
        "",
        "1 3 7 0\n",
    );
}

#[test]
fn conditional_slices_keep_borrowedness_of_the_selected_value() {
    check(
        r#"fn main(){
        let s=vec!['a','猫'];let mut p=&s[..1];
        p=if true {&s[..]} else {&s[..1]};
        println!("{p:?}");
        p=if false {&s[..]} else {let tail=&s[1..];tail};
        let mut v=p.to_vec();v.push('c');println!("{p:?} {v:?}");
    }"#,
        "",
        "['a', '猫']\n['猫'] ['猫', 'c']\n",
    );
    assert!(execute(
        "fn main(){let s=vec!['a'];let mut p=if true{&s[..]}else{&s[..0]};p.push('b');}"
    )
    .is_err());
    assert!(execute(
        "fn main(){let s=vec!['a'];let mut p=&s[..];p=if true{vec!['a']}else{vec!['b']};}"
    )
    .is_err());
}

#[test]
fn skipped_option_closures_preserve_character_result_types_without_running() {
    check(
        r#"fn main(){
        let empty="".chars().nth(0);
        let a=empty.map(|c|c).unwrap_or('?');
        let b=empty.and_then(|c|"abc".chars().nth(1/0)).unwrap_or('猫');
        let c=empty.map(|_|'🦀').map(|ch|ch).unwrap_or('x');
        let d=empty.map(|c|c.to_string().len()).unwrap_or(7);
        let e=empty.and_then(|c|c.to_digit(10)).unwrap_or(8);
        let f=empty.and_then(|c|Some(c)).unwrap_or('z');
        println!("{a} {b} {c} {d} {e} {f}");
    }"#,
        "",
        "? 猫 x 7 8 z\n",
    );
    assert!(execute(r#"fn main(){let x="".chars().nth(0).map(|c|c).unwrap_or(1);}"#).is_err());
}

#[test]
fn skipped_closure_inference_uses_lexical_bindings() {
    check(
        r#"fn main(){
        let x='a';let n:Option<i32>=None;
        let y=n.map(|_| if true {let x=1; x} else {0}).unwrap_or(0);
        let z=n.map(|x| if true {let x='猫';let t=x;t} else {'b'}).unwrap_or('?');
        let c="".chars().nth(0);
        let i=c.map(|ch| if true {let ch=ch.to_string().len();ch} else {1}).unwrap_or(5);
        let j=n.map(|_| if true {let x=1;let x='x';x} else {x}).unwrap_or('z');
        let k=n.map(|_| {let (x,t)=(1,x);t}).unwrap_or('k');
        println!("{y} {z} {i} {j} {k}");
    }"#,
        "",
        "0 ? 5 z k\n",
    );
}

#[test]
fn owned_character_slice_copies_can_pop_without_changing_the_source() {
    check(
        r#"fn main(){
        let s=vec!['a','猫'];let mut v=s[..].to_vec();
        v.pop();println!("{} {} {}",v.len(),v[0],s.len());
        v.pop();v.pop();println!("{}",v.len());
    }"#,
        "",
        "1 a 2\n0\n",
    );
    assert!(execute("fn main(){let s=vec!['a'];let mut v=&s[..];v.pop();}").is_err());
    assert!(execute("fn main(){let mut a=['a'];a.pop();}").is_err());
}

#[test]
fn owned_character_slice_copies_remove_characters_by_index() {
    check(
        r#"fn main(){
        let s=vec!['a','猫','🦀'];let mut v=s[..].to_vec();
        v.remove(0);let removed=v.remove(1);
        println!("{} {} {} {}",v.len(),v[0],removed,s.len());
    }"#,
        "",
        "1 猫 🦀 3\n",
    );
    assert!(execute("fn main(){let s=vec!['a'];let mut p=&s[..];p.remove(0);}").is_err());
    assert!(execute("fn main(){let mut v=['a'];v.remove(0);}").is_err());
    assert!(execute("fn main(){let mut v=vec!['a'];v.remove(1);}").is_err());
}

#[test]
fn selected_match_arm_preserves_character_slice_borrows() {
    check(
        r#"fn main(){
        let s=vec!['猫','b'];let mut p=&s[..1];
        p=match 0 {0=>&s[..],_=>&s[..1]};
        println!("{} {}",p.len(),p[0]);
        p=match 1 {0=>&s[20..],_=>{&s[1..]}};
        println!("{} {}",p.len(),p[0]);
    }"#,
        "",
        "2 猫\n1 b\n",
    );
    assert!(
        execute("fn main(){let s=vec!['a'];let mut p=match 0{_=>&s[..]};p.remove(0);}").is_err()
    );
    assert!(
        execute("fn main(){let s=vec!['a'];let mut p=&s[..];p=match 0{_=>s[..].to_vec()};}")
            .is_err()
    );
}

#[test]
fn cloning_character_options_preserves_present_and_missing_values() {
    check(
        r#"fn main(){
        let opt="猫".chars().nth(0);let copied=opt.clone();
        let missing="".chars().nth(0);let empty=missing.clone();
        println!("{} {} {}",copied.unwrap(),opt.unwrap(),empty.unwrap_or('?'));
    }"#,
        "",
        "猫 猫 ?\n",
    );
    assert!(execute(
        r#"fn main(){let opt="".chars().nth(0);let c=opt.clone();let n=c.unwrap_or(1);}"#
    )
    .is_err());
}

#[test]
fn empty_char_annotations_drive_string_collection_before_push() {
    check(
        r#"fn main(){
        let v:Vec<char>=vec![];let w:Vec<char>=Vec::new();let z=Vec::<char>::new();
        let a=v.iter().collect::<String>();let b=w.iter().collect::<String>();
        let c=z.iter().collect::<String>();
        println!("{:?} {:?} {:?}",a,b,c);
        let mut numbers:Vec<_>=vec![];numbers.push(42);println!("{}",numbers[0]);
    }"#,
        "",
        "\"\" \"\" \"\"\n42\n",
    );
    assert!(execute("fn main(){let mut v:Vec<char>=vec![];v.push(1);}").is_err());
}

#[test]
fn custom_sort_binds_characters_and_leaves_the_slice_source_unchanged() {
    check(
        r#"fn main(){
        let s=vec!['猫','b','a'];let mut v=s[..].to_vec();
        v.sort_by_key(|c|*c as u32);
        println!("{}{}{} {}",v[0],v[1],v[2],s[0]);
        v.sort_by(|a,b|b.cmp(a));println!("{}{}",v[0],v[2]);
        v.sort_unstable_by_key(|&c|c);println!("{}{}",v[0],v[2]);
        v.sort_unstable_by(|&a,&b|b.cmp(&a));println!("{}{}",v[0],v[2]);
    }"#,
        "",
        "ab猫 猫\n猫a\na猫\n猫a\n",
    );
    assert!(
        execute("fn main(){let s=vec!['b','a'];let mut p=&s[..];p.sort_by_key(|c|*c);}").is_err()
    );
    assert!(execute("fn main(){let mut v=vec!['a'];v.sort_by_key(|c|*c+1);}").is_err());
}

#[test]
fn searches_on_character_copies_and_slices_bind_character_probes() {
    check(
        r#"fn main(){
        let s=vec!['a','z','猫'];let v=s[..].to_vec();let p=&s[..];
        let n=v.partition_point(|c|(*c as u32)<109);
        let i=v.binary_search(&'猫').unwrap();
        let j=p.binary_search_by(|c|c.cmp(&'z')).unwrap();
        let k=v.binary_search_by_key(&'a',|&c|c).unwrap();
        let l=v.binary_search_by_key(&122,|c|*c as u32).unwrap();
        println!("{n} {i} {j} {k} {l}");
    }"#,
        "",
        "1 2 1 0 1\n",
    );
    assert!(execute("fn main(){let v=vec!['a'];let n=v.binary_search(&97);}").is_err());
}

#[test]
fn present_character_options_round_trip_through_some() {
    check(
        r#"fn main(){
        let a="a".chars().nth(0).and_then(|c|Some(c)).unwrap();
        let b=Some('猫').and_then(|c|Some(c)).map(|c|c.to_string().len()).unwrap();
        let c=Some('🦀');println!("{a} {b} {}",c.unwrap());
    }"#,
        "",
        "a 3 🦀\n",
    );
    assert!(execute("fn main(){let v=Some('a');let n=v.unwrap_or(0);}").is_err());
}

#[test]
fn character_options_match_literals_ranges_and_alternatives() {
    check(
        r#"fn main(){
        let a=match "a".chars().nth(0){Some('a')=>1,_=>0};
        let b=match Some('猫'){Some('a'..='z')=>0,Some('犬'|'猫')=>2,_=>0};
        let c=match Some('z'){Some('a'..'z')=>0,Some('a'..='z')=>3,_=>0};
        let d=match "".chars().nth(0){Some('a')=>0,None=>4,_=>0};
        println!("{a} {b} {c} {d}");
    }"#,
        "",
        "1 2 3 4\n",
    );
    assert!(execute("fn main(){let v=match Some('a'){Some(97)=>1,_=>0};}").is_err());
}

#[test]
fn predicate_iterators_preserve_chars_and_reference_depth() {
    check(
        r#"fn main(){
        let s=vec!['a','b','猫'];let v=s[..].to_vec();let p=&s[..];
        let any=v.iter().any(|&c|(c as u32)==97);
        let all=p.iter().all(|c|*c!='z');
        let found=v.iter().find(|c|**c=='猫');let ch=found.unwrap();
        let copied=v.iter().copied().find(|&c|c=='b').unwrap();
        let miss=v.iter().find(|&&c|c=='z');
        println!("{any} {all} {} {copied} {miss:?}",*ch);
    }"#,
        "",
        "true true 猫 b None\n",
    );
    assert!(execute("fn main(){let v=vec!['a'];let t=v.iter().any(|&c|c==97);}").is_err());
}

#[test]
fn character_option_events_keep_their_type_even_when_empty() {
    let src = r#"fn main(){
        let mut opt="猫".chars().nth(0);opt=None;opt=Some('🦀');
        let absent="".chars().nth(0);let n=Some(29483);
    }"#;
    let events = serde_json::to_value(execute(src).unwrap()).unwrap();
    let entries: Vec<_> = events
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "VariableDeclared" || e["kind"] == "VariableChanged")
        .map(|e| {
            (
                e["name"].as_str().unwrap(),
                e["value"].as_str().unwrap(),
                e["layout"].as_str(),
            )
        })
        .collect();
    assert_eq!(
        entries,
        vec![
            ("opt", "Some('猫')", Some("charOption")),
            ("opt", "None", Some("charOption")),
            ("opt", "Some('🦀')", Some("charOption")),
            ("absent", "None", Some("charOption")),
            ("n", "Some(29483)", None),
        ]
    );
}

#[test]
fn declared_empty_character_options_retain_layout_in_profile_and_trace() {
    let src = r#"fn main(){
        let mut opt:Option<char>=None;opt=Some('猫');
        let r:Option<&char>=None;
    }"#;
    let events = execute(src).unwrap();
    let decl = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="opt"))
        .unwrap();
    assert_eq!(decl.layout.as_deref(), Some("charOption"));
    let reference = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="r"))
        .unwrap();
    assert_eq!(reference.layout.as_deref(), Some("refCharOption"));
    let report = run_profile(
        src,
        "",
        rust_engine::Config {
            light: true,
            at: reference.step,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report
        .scalars
        .contains(&("opt".into(), "Some('猫')".into())));
}

#[test]
fn character_maps_distinguish_identity_and_dereference() {
    check(
        r#"fn main(){
        let v=vec!['a'];
        let found=v.iter().find(|&&c|c=='a');
        let c=found.map(|c|c).unwrap();
        let copied=found.map(|c|*c).unwrap();
        let pattern=found.map(|&c|c).unwrap();
        let wrapped=found.and_then(|c|Some(c)).unwrap();
        println!("{} {} {} {}",*c,copied as u32,pattern,*wrapped);
    }"#,
        "",
        "a 97 a a\n",
    );
    assert!(execute("fn main(){let v=vec!['a'];let c=v.iter().find(|&&c|c=='a').map(|c|*c).unwrap();println!(\"{}\",*c);}").is_err());
}

#[test]
fn missing_character_maps_keep_reference_depth_without_running_the_body() {
    let src = r#"fn main(){
        let v=vec!['a'];let missing=v.iter().find(|&&c|c=='z');
        let identity=missing.map(|c|{println!("unexpected");let x=c;x});
        let copied=missing.map(|c|*c);
        let pattern=missing.map(|&c|c);
        let wrapped=missing.and_then(|c|Some(c));
    }"#;
    check(src, "", "");
    let events = execute(src).unwrap();
    for (binding, layout) in [
        ("identity", "refCharOption"),
        ("copied", "charOption"),
        ("pattern", "charOption"),
        ("wrapped", "refCharOption"),
    ] {
        let event = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name==binding))
            .unwrap();
        assert_eq!(event.layout.as_deref(), Some(layout), "{binding}");
    }
}

#[test]
fn character_extrema_preserve_item_type_and_borrowing() {
    check(
        r#"fn main(){
        let s=vec!['b','a','猫'];let v=s[..].to_vec();
        let lo=v.iter().copied().min().unwrap();
        let hi=v.iter().max().unwrap();
        let first=v.iter().rev().take(2).min().unwrap();
        let filtered=v.iter().filter(|&&c|c!='猫').max().unwrap();
        let empty=v.iter().take(0).copied().max().unwrap_or('?');
        let moved=v.into_iter().max().unwrap();
        println!("{} {} {} {} {} {}",lo as u32,*hi,*first,*filtered,empty,moved);
    }"#,
        "",
        "97 猫 a b ? 猫\n",
    );
}

#[test]
fn filtered_character_counts_are_integers() {
    let src = r#"fn main(){
        let s=vec!['a','b'];let v=s[..].to_vec();
        let n=v.iter().filter(|&&c| (c as u32)==97).count();
        let copied=v.iter().copied().filter(|&c|c=='b').count();
        let empty=v.iter().filter(|&&c|c=='猫').count();
        println!("{n} {copied} {empty} {}",n+copied+empty);
    }"#;
    check(src, "", "1 1 0 2\n");
    let events = execute(src).unwrap();
    let count = events
        .iter()
        .find(|e| matches!(&e.action, Action::VariableDeclared{name,..} if name=="n"))
        .unwrap();
    assert_eq!(count.layout, None);
}

#[test]
fn predicate_aliases_keep_both_character_references() {
    check(
        r#"fn main(){
        let v=vec!['a'];
        let found=v.iter().find(|c| if true {let d=c; **d=='a'} else {false});
        let other=v.iter().find(|c| if true {let d=c; let e=*d; *e=='a'} else {false});
        println!("{found:?} {other:?}");
    }"#,
        "",
        "Some('a') Some('a')\n",
    );
}

#[test]
fn copied_character_slices_can_map_to_integers() {
    check(
        r#"fn main(){
        let s=vec!['a','b'];let v=s[..].to_vec();
        let n=v.iter().map(|c| *c as u32).sum::<u32>();
        let codes=v.iter().copied().map(|c| c as u32).collect::<Vec<u32>>();
        println!("{n} {codes:?}");
    }"#,
        "",
        "195 [97, 98]\n",
    );
    assert!(
        execute("fn main(){let v=vec!['a'];let n=v.iter().map(|c| *c).sum::<u32>();}").is_err()
    );
    assert!(execute(
        "fn main(){let v=vec!['a'];let n=v.iter().filter_map(|&c| Some(c)).sum::<u32>();}"
    )
    .is_err());
}

#[test]
fn character_predicates_switch_to_numbers_after_mapping() {
    check(
        r#"fn main(){
        let s=vec!['a','猫','b'];let v=s[..].to_vec();
        let m=v.iter().filter(|&&c|c!='猫').map(|&c|c as u32)
            .filter(|&n|n>97).map(|n|n+1).max().unwrap();
        let n=v.iter().copied().filter_map(|c|if c=='猫'{None}else{Some(c as u32)}).sum::<u32>();
        let high=v.iter().map(|c| *c as u32).max().unwrap();
        let count=v.iter().filter_map(|&c| Some(c)).count();
        println!("{m} {n} {high} {count}");
    }"#,
        "",
        "99 195 29483 3\n",
    );
}

#[test]
fn filter_map_can_keep_characters_until_the_numeric_map() {
    check(
        r#"fn main(){
        let v=vec!['a','b'];
        let n=v.iter().filter_map(|&c|Some(c)).map(|c|c as u32).sum::<u32>();
        let m=v.iter().filter_map(|c|Some(c)).map(|c|*c as u32).sum::<u32>();
        let hi=v.iter().filter_map(|&c|Some(c)).max().unwrap();
        println!("{n} {m} {hi}");
    }"#,
        "",
        "195 195 b\n",
    );
}

#[test]
fn filtered_character_copies_collect_as_characters() {
    check(
        r#"fn main(){
        let s=vec!['a','b'];let v=s[..].to_vec();
        let selected=v.iter().copied().filter(|&c|(c as u32)==97).collect::<Vec<char>>();
        let empty=v.iter().copied().filter(|&c|c=='z').collect::<Vec<char>>();
        let text:String=v.iter().copied().filter(|&c|c!='b').collect();
        let mapped=v.iter().map(|&c|c).filter(|&c|c=='b').collect::<String>();
        let last=empty.iter().copied().max().unwrap_or('?');
        println!("{selected:?} {} {text} {last} {mapped}",selected.iter().collect::<String>());
    }"#,
        "",
        "['a'] a a ? b\n",
    );
}

#[test]
fn filtered_out_character_results_keep_their_option_shape() {
    let src = r#"fn main(){
        let v=vec!['a'];
        let c=v.iter().filter_map(|&c|Some(c)).filter(|&c|c=='z').max().unwrap_or('?');
        let missing=v.iter().filter_map(|c|Some(c)).filter(|&&c|c=='z').min();
        let all_none=v.iter().filter_map(|&c|if c=='z'{Some(c)}else{None}).min().unwrap_or('!');
        println!("{c} {missing:?} {all_none}");
    }"#;
    check(src, "", "? None !\n");
    let events = execute(src).unwrap();
    let missing = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="missing"))
        .unwrap();
    assert_eq!(missing.layout.as_deref(), Some("refCharOption"));
}

#[test]
fn empty_character_pipelines_infer_mappings_without_calling_them() {
    check(
        r#"fn main(){
        let v=vec!['a'];
        let empty=v.iter().take(0).filter_map(|&c|{println!("unexpected");Some(c)}).collect::<Vec<char>>();
        let selected=v.iter().filter(|&&c|c=='z').filter_map(|c|{let x=*c;Some(x)}).max().unwrap_or('?');
        let n=v.iter().take(0).filter_map(|&c|Some(c)).map(|c|c as u32).min().unwrap_or(42);
        let text=empty.iter().collect::<String>();
        println!("{} {selected} {n}",text.len());
    }"#,
        "",
        "0 ? 42\n",
    );
}

#[test]
fn scalar_match_binds_characters_from_owned_slice_copies() {
    check(
        r#"fn main(){
        let s=vec!['a','猫'];let v=s[..].to_vec();
        let n=match v[0] { c=>c as u32 };
        let c='z';
        let ch=match v[1] { c if c=='a'=>'!', c=>c };
        let r=v.iter().max().unwrap();
        let borrowed=match r { x=>*x };
        println!("{n} {ch} {c} {borrowed}");
    }"#,
        "",
        "97 猫 z 猫\n",
    );
}

#[test]
fn scalar_character_matches_allow_ranges_and_alternatives() {
    check(
        r#"fn main(){
        let s=vec!['a','猫','z'];let v=s[..].to_vec();
        let a=match v[0]{'a'..='z'=>1,_=>0};
        let b=match v[1]{'犬'|'猫'=>2,_=>0};
        let c=match v[2]{'a'..'z'=>0,c if c=='z'=>3,_=>0};
        let d=match '🐈' {'a'..='z'|'🐈'=>4,_=>0};
        println!("{a} {b} {c} {d}");
    }"#,
        "",
        "1 2 3 4\n",
    );
    assert!(execute("fn main(){let result=match 'a'{97..=122=>1,_=>0};}").is_err());
    assert!(execute("fn main(){let result=match 'a'{97=>1,_=>0};}").is_err());
}
