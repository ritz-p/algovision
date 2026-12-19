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
    assert!(execute_with_input("fn main(){input!{s:[String;1]}}", &"a".repeat(8193)).is_err());
    assert!(execute_with_input("fn main(){input!{a:[[i32]]}}", "2 1 2 1").is_err());
}
#[test]
fn segmented_remove_returns_a_diagnostic_before_changing_cells() {
    let src = r#"fn main(){
 input!{mut rows:[[i32]]}
 let removed=rows.remove(0);
 println!("{:?}",rows);
 }"#;
    let failure = execute_with_input(src, "2 1 7 1 8").unwrap_err();
    assert!(failure.error.message.contains("remove"));
    assert_eq!(
        output(
            r#"fn main(){input!{mut a:[i32]}let x=a.remove(0);println!("{} {:?}",x,a);}"#,
            "2 7 8"
        ),
        ["7 [8]"]
    );
}
#[test]
fn segmented_emptiness_counts_rows_even_when_all_rows_are_empty() {
    let src = r#"fn main(){input!{rows:[[i32]]}println!("{} {}",rows.len(),rows.is_empty());}"#;
    assert_eq!(output(src, "0"), ["0 true"]);
    assert_eq!(output(src, "1 0"), ["1 false"]);
    assert_eq!(output(src, "2 0 0"), ["2 false"]);
}
#[test]
fn segmented_debug_keeps_rows_through_clones_and_parentheses() {
    let src = r#"fn main(){
 input!{words:[String],rows:[[i32]],grid:[Chars;2]}
 println!("{:?}",words.clone());
 println!("{:?}",(rows));
 println!("{:?}",((rows).clone()));
 println!("{:?}",grid.clone());
 }"#;
    assert_eq!(
        output(src, "1 cat 3 1 7 0 2 8 9 abc 猫"),
        [
            r#"["cat"]"#,
            "[[7], [], [8, 9]]",
            "[[7], [], [8, 9]]",
            "[['a', 'b', 'c'], ['猫']]"
        ]
    );
}
#[test]
fn segmented_parenthesized_bindings_retain_shape() {
    let src = r#"fn main(){
 input!{rows:[[i32]],words:[String]}
 let copy=((rows.clone()));
 let names=(words);
 println!("{}",copy.len());
 println!("{:?} {} {:?}",copy,copy[1][0],names);
 }"#;
    assert_eq!(
        output(src, "2 2 7 8 1 9 2 cat 猫"),
        ["2", r#"[[7, 8], [9]] 9 ["cat", "猫"]"#]
    );
}
#[test]
fn segmented_slices_select_rows_and_rebase_offsets() {
    let src = r#"fn main(){
 input!{rows:[[i32]]}
 let first=rows[..1].to_vec();
 let tail=(&rows[1..=2]);
 let empty=rows[3..].to_vec();
 println!("{:?}",first);
 println!("{} {:?} {} {}",tail.len(),tail,tail[1][0],empty.is_empty());
 println!("{:?} {:?}",&rows[1..2],rows[2..].to_vec());
 }"#;
    assert_eq!(
        output(src, "3 2 7 8 0 1 9"),
        ["[[7, 8]]", "2 [[], [9]] 9 true", "[[]] [[9]]"]
    );
    let bad = "fn main(){input!{rows:[[i32]]}let x=rows[..3].to_vec();}";
    assert!(execute_with_input(bad, "2 2 7 8 1 9").is_err());
}
#[test]
fn segmented_text_slices_preserve_unicode_and_cell_indices() {
    let src = r#"fn main(){
 input!{words:[String]}
 let names=(words[1..].to_vec());
 println!("{:?} {} {}",names,names[0],names[0].len());
 }"#;
    let input = "3 cat 猫 東京";
    assert_eq!(output(src, input), [r#"["猫", "東京"] 猫 3"#]);
    let events = trace(src, input);
    assert!(events.iter().any(|event| matches!(
        &event.action,
        Action::ArrayCreated { name, hint: Some(hint), .. }
            if name == "names" && hint.fields["labels"] == "0,1,3"
    )));
    let indices: Vec<_> = events
        .into_iter()
        .filter_map(|event| match event.action {
            Action::ArrayRead { name, index, .. } if name == "words" => Some(index),
            _ => None,
        })
        .collect();
    assert_eq!(indices, [3, 4, 5]);
}
#[test]
fn segmented_slice_evaluates_the_bound_once_and_copies_whole_rows() {
    let src = r#"fn main(){
 input!{rows:[[i32]]}
 let mut bounds=vec![1,2];
 let mut first=rows[..bounds.remove(0)].to_vec();
 first[0][1]=4;
 println!("{:?} {:?} {:?}",first,rows,bounds);
 }"#;
    assert_eq!(output(src, "2 2 7 8 1 9"), ["[[7, 4]] [[7, 8], [9]] [2]"]);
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
