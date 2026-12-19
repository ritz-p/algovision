use algovision_trace::Action;
use rust_engine::{execute_with_input, MAX_STDIN};

fn output(src: &str, stdin: &str) -> String {
    execute_with_input(src, stdin)
        .unwrap_or_else(|e| panic!("{:?}", e.error))
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn local_stdin_shadows_only_the_unqualified_reader() {
    let src = r#"use std::io;
        fn stdin() -> i32 { 7 }
        fn main() {
            let n = stdin();
            let mut s = String::new();
            io::stdin().read_line(&mut s).unwrap();
            let rest = std::io::read_to_string(std::io::stdin()).unwrap();
            println!("{} {} {}", n, s.trim(), rest);
        }"#;
    assert_eq!(output(src, "first\nlast"), "7 first last");
}

#[test]
fn tail_reads_return_byte_counts_and_advance_once() {
    let src = r#"use std::io::{stdin, Read};
        fn line() -> usize {
            let mut s = String::new();
            stdin().read_line(&mut s).unwrap()
        }
        fn rest() -> usize {
            let mut s = String::new();
            stdin().read_to_string(&mut s).expect("read")
        }
        fn main() {
            let first = line();
            let remaining = rest();
            let eof = line();
            println!("{} {} {}", first, remaining, eof);
        }"#;
    assert_eq!(output(src, "猫\nab"), "4 2 0");
}

#[test]
fn whitespace_methods_on_records_are_not_input_iterators() {
    let src = r#"
        struct Counter { value: i32 }
        impl Counter {
            fn split_whitespace(&self) -> i32 { self.value }
            fn split_ascii_whitespace(&self) -> i32 { self.value + 1 }
        }
        fn main() {
            let c = Counter { value: 7 };
            let n = c.split_whitespace();
            let m: i32 = c.split_ascii_whitespace();
            println!("{} {}", n, m);
        }"#;
    assert_eq!(output(src, ""), "7 8");
}

#[test]
fn swap_preserves_characters_and_checks_bounds() {
    let src = r#"use proconio::{input, marker::Chars};
        fn main() {
            input! { mut s: Chars }
            s.swap(0, 1);
            println!("{} {}", s[0], s[1] == '猫');
        }"#;
    assert_eq!(output(src, "猫a"), "a true");
    assert!(execute_with_input(src, "猫").is_err());
    assert!(execute_with_input(&src.replace("mut s", "s"), "猫a").is_err());
}

#[test]
fn range_parse_uses_the_bound_vector_element_type() {
    let src = r#"fn main() {
        let buf = std::io::read_to_string(std::io::stdin()).unwrap();
        let mut it = buf.split_whitespace();
        let a: Vec<u8> = (0..2).map(|_| it.next().unwrap().parse().unwrap()).collect();
        println!("{} {}", a[0], a[1]);
    }"#;
    assert_eq!(output(src, "0 255"), "0 255");
    for input in ["0 256", "-1 2"] {
        let err = execute_with_input(src, input).unwrap_err();
        assert!(err.error.message.contains("u8"));
    }
}

#[test]
fn range_parse_uses_the_collect_element_type() {
    let src = r#"fn main() {
        let buf = std::io::read_to_string(std::io::stdin()).unwrap();
        let mut it = buf.split_whitespace();
        let a = (0..1).map(|_| it.next().unwrap().parse().expect("integer")).collect::<Vec<i8>>();
        println!("{}", a[0]);
    }"#;
    assert_eq!(output(src, "-128"), "-128");
    for input in ["-129", "128"] {
        let err = execute_with_input(src, input).unwrap_err();
        assert!(err.error.message.contains("i8"));
    }
}

#[test]
fn range_parse_uses_the_hint_for_a_mapped_iterator() {
    let src = r#"fn main() {
        let buf = std::io::read_to_string(std::io::stdin()).unwrap();
        let mut it = buf.split_whitespace().map(|s| s.parse().unwrap());
        let a: Vec<u8> = (0..1).map(|_| (it.next().unwrap())).collect::<Vec<_>>();
        println!("{}", a[0]);
    }"#;
    assert_eq!(output(src, "255"), "255");
    assert!(execute_with_input(src, "-1").is_err());
}

#[test]
fn range_collection_tracks_each_word_beyond_the_shared_origin_limit() {
    let src = r#"fn main() {
        let buf = std::io::read_to_string(std::io::stdin()).unwrap();
        let mut it = buf.split_whitespace();
        let n = it.next().unwrap().parse::<usize>().unwrap();
        let a: Vec<i64> = (0..n).map(|_| it.next().unwrap().parse::<i64>().unwrap()).collect();
    }"#;
    let events = execute_with_input(src, &format!("32 {}", "7 ".repeat(32)))
        .unwrap_or_else(|e| panic!("{:?}", e.error));
    let reads: Vec<_> = events
        .iter()
        .filter(|e| matches!(&e.action, Action::VariableChanged { name, .. } if name == "it"))
        .map(|e| e.step)
        .collect();
    let array = events
        .iter()
        .find(|e| matches!(&e.action, Action::ArrayCreated { name, .. } if name == "a"))
        .unwrap();
    let data = &array.flow.as_ref().unwrap().data;
    assert_eq!(reads.len(), 33);
    assert_eq!(data.cells.len(), 32);
    assert!(!data.partial);
    for (cell, &step) in data.cells.iter().zip(&reads[1..]) {
        assert_eq!(cell.len(), 1);
        assert_eq!(cell[0].step, step);
    }
}

#[test]
fn trim_dispatches_to_the_receiver_method() {
    let src = r#"
        struct Counter { value: i32 }
        impl Counter { fn trim(&self) -> i32 { self.value } }
        fn main() {
            let c = Counter { value: 7 };
            let n: i32 = c.trim();
            let s = String::from("  abc  ");
            println!("{} {} {}", c.trim(), n, s.trim());
        }"#;
    assert_eq!(output(src, ""), "7 7 abc");
}

#[test]
fn cloned_chars_keep_character_indexing() {
    let src = r#"use proconio::{input, marker::Chars};
        fn main() {
            input! { s: Chars }
            let mut copy = s.clone();
            println!("{} {}", copy[0], copy[1] == 'あ');
            copy[0] = '猫';
            println!("{} {}", s[0], copy[0]);
        }"#;
    assert_eq!(output(src, "aあ"), "a true,a 猫");
}

#[test]
fn cloned_char_rows_keep_character_indexing() {
    let src = r#"use proconio::{input, marker::Chars};
        fn main() {
            input! { h: usize, grid: [Chars; h] }
            let mut copy: Vec<Vec<char>> = grid.clone();
            println!("{}", copy[1][0]);
            copy[1][0] = '.';
            println!("{} {}", grid[1][0], copy[1][0]);
        }"#;
    assert_eq!(output(src, "2 ab\n猫d"), "猫,猫 .");
}

#[test]
fn lines_and_collect() {
    let src = r#"use std::io; fn main(){
      let mut line=String::new();
      let len=io::stdin().read_line(&mut line).unwrap();
      let n:usize=line.trim().parse().unwrap();
      line.clear();
      io::stdin().read_line(&mut line).expect("line");
      let a:Vec<i32>=line.split_whitespace().map(|x| x.parse().unwrap()).collect();
      println!("{} {} {} {}",len,n,a[0],a[1]);
    }"#;
    assert_eq!(output(src, "2\r\n -3　4\n"), "3 2 -3 4");
    assert!(execute_with_input(src, "2\n2147483648 4").is_err());
}
#[test]
fn append_bytes_and_eof() {
    let src = r#"use std::io::{self,BufRead};fn main(){
    let mut h=io::stdin().lock();let mut s=String::new();
    for _ in 0..3 {let n=h.read_line(&mut s).unwrap();println!("{}",n);}
    println!("{}",s);
    }"#;
    assert_eq!(output(src, "あ\nb"), "4,1,0,あ\nb");
}
#[test]
fn bulk_and_iterator() {
    let src = r#"use std::io::{self,Read};fn main(){
    let mut buf=String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it=buf.split_ascii_whitespace();
    let n=it.next().unwrap().parse::<usize>().unwrap();
    let a:Vec<i64>=(0..n).map(|_|it.next().unwrap().parse::<i64>().unwrap()).collect();
    println!("{} {}",a[0],a[1]);}"#;
    assert_eq!(output(src, "2 9\n -4"), "9 -4");
    assert!(execute_with_input(src, "2 1").is_err());
    let mapped = r#"fn main(){let buf=std::io::read_to_string(std::io::stdin()).unwrap();
    let mut it=buf.split_whitespace().map(|s|s.parse::<i32>().unwrap());
    let n=it.next().unwrap();
    let v=it.take(n).collect::<Vec<_>>();println!("{}",v[1]);}"#;
    assert_eq!(output(mapped, "2 5 8 3"), "8");
}
#[test]
fn macro_fields_and_repeated_calls() {
    let src = r#"use proconio::{input,marker::Usize1};
    fn main(){input!{n:usize, mut a:[i32;n],}
    a[0]+=1;
    for _ in 0..n { proconio::input!{x:Usize1} println!("{}",a[x]); }
    }"#;
    assert_eq!(output(src, "2 4 9\n2 1"), "9,5");
    assert!(execute_with_input(src, "2 4 9 1 0").is_err());
}
#[test]
fn matrix_edges_and_markers() {
    let src = r#"use proconio::{input,marker::*};
    fn main(){input!{h:usize,w:usize, a:[[i32;w];h],edges:[(Usize1,Usize1);2],p:(usize,i64),s:[Chars;h], b:Bytes,v:[i32]}
    println!("{} {} {} {} {} {}",a[1][0],edges[0][1],p.0,s[0][0],b[1],v[1]);}"#;
    assert_eq!(
        output(src, "2 2 1 2 3 4 1 2 2 1 8 9 あa bb ab 2 6 7"),
        "3 1 8 あ 98 7"
    );
}
#[test]
fn errors_and_limits() {
    let src = "fn main(){input!{n:usize, a:[u8;n]}}";
    for stdin in ["", "-1", "8193", "1 256", "1 -1", "1 fn", "2 1"] {
        assert!(execute_with_input(src, stdin).is_err(), "{stdin}");
    }
    assert!(execute_with_input(src, "0").is_ok());
    assert!(execute_with_input("fn main(){}", &"a".repeat(MAX_STDIN + 1)).is_err());
    assert!(execute_with_input("fn main(){}", &"a".repeat(MAX_STDIN)).is_ok());
}
#[test]
fn shadow_and_markers() {
    let src = r#"fn main(){let mut n=String::new();
 std::io::stdin().read_line(&mut n).unwrap();
 let n:usize=n.trim().parse().unwrap();println!("{}",n+1);}"#;
    assert_eq!(output(src, "41"), "42");
    let src = r#"use proconio::{input,marker::*};
 fn main(){input!{c:Chars, b:Bytes, msg:String}
 if c[0]=='あ' && b[1]==b'a' {println!("{}",msg);}}"#;
    assert_eq!(output(src, "あい ba hello"), "hello");
}
#[test]
fn consume_immutable_iterator_and_keep_partial_history() {
    let src = r#"fn main(){let buf=std::io::read_to_string(std::io::stdin()).unwrap();
 let words=buf.split_whitespace().map(|s|s.parse::<i64>().unwrap());
 let data:Vec<i64>=words.collect();println!("{}",data[0]);}"#;
    assert_eq!(output(src, "-9 2"), "-9");
    let failed =
        execute_with_input("fn main(){ input!{ n:usize, a:[usize;n] } }", "3 4 2").unwrap_err();
    assert!(failed.error.message.contains("不足"));
    assert!(failed
        .history
        .iter()
        .any(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="n")));
}
