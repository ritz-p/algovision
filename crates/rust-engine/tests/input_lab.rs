use algovision_trace::{Action, Event};
use rust_engine::execute_with_input;

fn trace(src: &str, stdin: &str) -> Vec<Event> {
    execute_with_input(src, stdin).unwrap_or_else(|e| panic!("{:?}", e.error))
}
fn output(src: &str, stdin: &str) -> Vec<String> {
    trace(src, stdin)
        .into_iter()
        .filter_map(|e| match e.action {
            Action::Output { text } => Some(text),
            _ => None,
        })
        .collect()
}
fn reads<'a>(src: &str, stdin: &'a str) -> Vec<&'a str> {
    trace(src, stdin)
        .iter()
        .filter_map(|e| e.input_span.map(|[a, b]| &stdin[a..b]))
        .collect()
}
#[test]
fn proconio_records_real_utf8_spans() {
    let src = "fn main(){input!{s:String,n:usize,a:[i32;n]} input!{last:usize}}";
    assert_eq!(reads(src, "  猫　2  1 1\n 1"), ["猫", "2", "1 1", "1"]);
}
#[test]
fn stdio_handles_duplicates_and_unrelated_text() {
    let src = r#"fn main(){
 let buf=std::io::read_to_string(std::io::stdin()).unwrap();
 let mut it=buf.split_whitespace();
 let a=it.next().unwrap();
 let b=it.next().unwrap();
 let mut other="x y".split_whitespace();let z=other.next().unwrap();
 }"#;
    let events = trace(src, "猫  猫");
    let spans: Vec<_> = events.iter().filter_map(|e| e.input_span).collect();
    assert_eq!(spans, [[0, 8], [0, 3], [5, 8]]);
}
#[test]
fn lines_next_and_for_share_stdin() {
    let src = r#"use std::io::{self,BufRead}; fn main(){
 let mut lines=io::stdin().lock().lines();
 let n:usize=lines.next().unwrap().unwrap().parse().unwrap();
 println!("{}",n);
 for line in lines {let line=line.unwrap();println!("{}",line);}
 }"#;
    assert_eq!(output(src, "2\r\n\n猫\n"), ["2", "", "猫"]);
    assert_eq!(output(src, "1\nabc"), ["1", "abc"]);
    assert!(execute_with_input(src, "").is_err());
}
#[test]
fn while_and_map_while_handle_eof() {
    let src = r#"use std::io::{stdin,BufRead};fn main(){
 let mut it=stdin().lines();
 while let Some(line)=it.next(){println!("{}",line.expect("ok"));break;}
 for line in stdin().lock().lines().map_while(Result::ok){println!("{}",line);}
 }"#;
    assert_eq!(output(src, "aa\r\nb\nc\r"), ["aa", "b", "c\r"]);
    assert!(output(src, "").is_empty());
}
#[test]
fn jagged_rows_include_empty_rows() {
    let src = r#"use proconio::input;fn main(){
 input!{n:usize,mut rows:[[i32];n]}
 rows[2][0]+=1;
 println!("{} {} {} {}",rows.len(),rows[1].len(),rows[2][0],rows[0][1]);
 for row in &rows {println!("{:?}",row);}
 println!("{:?}",rows);
 }"#;
    assert_eq!(
        output(src, "3 2 4 5 0 1 8"),
        ["3 0 9 5", "[4, 5]", "[]", "[9]", "[[4, 5], [], [9]]"]
    );
    assert!(execute_with_input(src, "3 2 4 5 0 0").is_err());
    assert!(execute_with_input("fn main(){input!{a:[[usize]]}let x=a[0][0];}", "2 0 1 7").is_err());
}
#[test]
fn string_lists_and_jagged_chars() {
    let src = r#"use proconio::{input,marker::Chars};fn main(){
 input!{words:[String],grid:[Chars;2]}
 println!("{} {} {} {}",words.len(),words[0],words[1].len(),grid[1][0]);
 for w in words.iter(){println!("{}",w);}
 println!("{:?}",words);
 }"#;
    assert_eq!(
        output(src, "2 one 日本 abc 猫"),
        ["2 one 6 猫", "one", "日本", r#"["one", "日本"]"#]
    );
    assert!(execute_with_input("fn main(){input!{s:[String;1]}}", &"a".repeat(1025)).is_err());
    assert!(execute_with_input("fn main(){input!{a:[[i32]]}}", "2 1 2 1").is_err());
}
#[test]
fn line_and_token_offsets_survive_trimming_and_unwrap() {
    let src = r#"use std::io::{stdin,BufRead};fn main(){
 for line in stdin().lock().lines(){
    let line=line.unwrap();
    let mut it=line.trim().split_whitespace();
    let a=it.next().unwrap();
    let b=it.next().unwrap();
 }
 }"#;
    assert_eq!(
        reads(src, "  あ い \r\na b"),
        ["  あ い ", "あ", "い", "a b", "a", "b"]
    );
}
