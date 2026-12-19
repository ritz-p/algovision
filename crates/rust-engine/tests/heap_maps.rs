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
fn heap_maps_1() {
    check(
        r##"fn main(){use std::collections::HashMap;let mut m=HashMap::new();let c=m.entry(1).or_insert(0);*c+=1;println!("{}",m[&1]);}"##,
        "1",
    );
}
#[test]
fn heap_maps_2() {
    check(
        r##"fn main(){use std::collections::BTreeMap;let mut m=BTreeMap::new();m.entry(1).or_insert(vec![]).push(3);println!("{}",m[&1][0]);}"##,
        "3",
    );
}
#[test]
fn heap_maps_3() {
    check(
        r##"fn main(){use std::collections::HashMap;let mut m=HashMap::new();m.insert(1,3);let v:Vec<_>=m.values().cloned().collect();println!("{}",v[0]);}"##,
        "3",
    );
}
#[test]
fn heap_maps_4() {
    check(
        r##"fn main(){use std::collections::BTreeMap;let mut m=BTreeMap::new();m.insert(1,3);let mut it=m.range(1..);println!("{}",it.next().unwrap().1);}"##,
        "3",
    );
}
#[test]
fn heap_maps_5() {
    check(
        r##"fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push(Reverse(3));h.push(Reverse(1));let Reverse(x)=h.pop().unwrap();println!("{}",x);}"##,
        "1",
    );
}
#[test]
fn heap_maps_6() {
    check(
        r##"fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push((Reverse(3),2));h.push((Reverse(1),4));let (Reverse(x),y)=h.pop().unwrap();println!("{} {}",x,y);}"##,
        "1 4",
    );
}
#[test]
fn heap_maps_7() {
    check(
        r##"fn main(){use std::collections::BinaryHeap;use std::cmp::Reverse;let mut h=BinaryHeap::new();h.push(Reverse((3,2)));h.push(Reverse((1,4)));let Reverse((x,y))=h.pop().unwrap();println!("{} {}",x,y);}"##,
        "1 4",
    );
}
#[test]
fn heap_maps_8() {
    check(
        r##"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push((Reverse(1),2));h.push((Reverse(1),4));while let Some((Reverse(x),y))=h.pop(){println!("{} {}",x,y);}}"##,
        "1 41 2",
    );
}
#[test]
fn heap_maps_9() {
    check(
        r##"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse(('c',1)));h.push(Reverse(('a',2)));let Reverse((d,j))=h.pop().unwrap();println!("{} {}",d,j);}"##,
        "a 2",
    );
}
#[test]
fn heap_maps_10() {
    check(
        r##"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse(3));if let Some(&Reverse(x))=h.peek(){println!("{}",x);}let Reverse(y)=h.peek().unwrap();println!("{} {}",y,h.len());}"##,
        "33 1",
    );
}
#[test]
fn heap_maps_11() {
    check(
        r##"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,3);m.insert(2,5);let mut it=m.range(1..);if let Some((&k,v))=it.next_back(){println!("{} {}",k,*v);}while let Some((k,&v))=it.next(){println!("{} {}",*k,v);}}"##,
        "2 51 3",
    );
}
#[test]
fn heap_maps_12() {
    check(
        r##"use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert(2,Vec::new());m.get_mut(&2).unwrap().push(5);println!("{}",m[&2][0]);}"##,
        "5",
    );
}
#[test]
fn heap_maps_13() {
    check(
        r##"use std::collections::{BTreeMap,BTreeSet};fn main(){let mut m=BTreeMap::new();m.entry(2).or_insert(BTreeSet::new()).insert(5);println!("{}",m[&2].contains(&5));}"##,
        "true",
    );
}
#[test]
fn heap_maps_14() {
    check(
        r##"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,3);if let Some((k,&v))=m.range(1..).next(){println!("{} {}",*k,v);}}"##,
        "1 3",
    );
}
#[test]
fn nested_range() {
    check(
        r#"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.entry(3).or_insert(vec![]).push(7);m.entry(2).or_insert(vec![]).push(4);for (&k,row) in m.range_mut(2..){for v in row{println!("{} {}",k,*v);}}}"#,
        "2 43 7",
    );
}

#[test]
fn borrowed_peek_and_cursor_fields() {
    check(
        r#"use std::cmp::Reverse;use std::collections::BinaryHeap;fn main(){let mut h=BinaryHeap::new();h.push(Reverse(4));let Reverse(x)=h.peek().unwrap();println!("{}",*x);}"#,
        "4",
    );
    check(
        r#"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,3);let mut it=m.range(1..);while let Some(p)=it.next(){println!("{}",*p.1);}let mut it=m.range(..);while let Some(_)=it.next(){println!("x");}}"#,
        "3x",
    );
}
#[test]
fn empty_map_vector_promotes_on_first_push() {
    check(
        r#"use std::collections::HashMap;fn main(){let mut m=HashMap::new();m.insert(1,Vec::new());m.get_mut(&1).unwrap().push('a');m.entry(1).or_default().push('b');println!("{}",m[&1].len());}"#,
        "2",
    );
}

#[test]
fn heap_peek_pair_borrows_fields() {
    check(
        r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse((3,2)));let Reverse((a,b))=h.peek().unwrap();println!("{} {}",*a,*b);}"#,
        "3 2",
    );
}
#[test]
fn nested_order_and_defaults() {
    check(
        r#"use std::collections::{BTreeMap,BTreeSet};fn main(){let mut m=BTreeMap::new();m.entry(2).or_insert(BTreeSet::new()).insert(3);m.entry(2).or_default().insert(4);let mut n=m.clone();n.entry(1).or_default().insert(5);for (&k,row) in n.range_mut(..){println!("{} {}",k,row.len());}}"#,
        "1 12 2",
    );
}

#[test]
fn clone_and_loop() {
    check(
        r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse(('a',1)));let mut copy=h.clone();while let Some(Reverse((c,i)))=copy.pop(){println!("{} {}",c,i);}let mut n=BinaryHeap::new();n.push(Reverse(3));let mut y=n.clone();y.push(Reverse(1));let Reverse(a)=y.pop().unwrap();println!("{}",a);}"#,
        "a 11",
    );
}
#[test]
fn cursor_loop_guard() {
    let events=execute("use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,2);let mut it=m.range(..);let mut count=0;while let Some(_)=it.next(){count+=1;}}").unwrap();
    let write = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="count"))
        .unwrap();
    let guard = write.flow.as_ref().unwrap().guard.unwrap();
    assert!(matches!(
        events[guard - 1].action,
        Action::ConditionEvaluated { result: true }
    ));
}

#[test]
fn discarded_cursor_calls_consume_items() {
    check(
        r#"use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,3);m.insert(2,5);m.insert(3,7);let mut it=m.range(..);it.next();it.next_back();println!("{}",it.next().unwrap().1);it.next();}"#,
        "5",
    );
}

#[test]
fn range_cursor_copies_explicit_tuple_reference_patterns() {
    check(
        r#"use std::collections::BTreeSet;fn main(){let mut s=BTreeSet::new();s.insert((1,2));s.insert((3,4));let mut it=s.range(..);while let Some(&(a,b))=it.next(){println!("{} {}",a,b);}let mut it=s.range(..);while let Some(&p)=it.next_back(){println!("{}",p.1);}}"#,
        "1 23 442",
    );
}

#[test]
fn bound_pair_peek_is_borrowed() {
    check(
        r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse((3,2)));let top=h.peek();let Reverse((a,b))=top.unwrap();println!("{} {}",*a,*b);}"#,
        "3 2",
    );
}
#[test]
fn vacant_map_retains_ordered_set_default() {
    check(
        r#"use std::collections::{HashMap,BTreeSet};fn main(){let mut m=HashMap::new();m.entry(1).or_insert(BTreeSet::new()).insert(1);m.remove(&1);m.entry(2).or_default().insert(5);m.entry(2).or_default().insert(3);for x in &m[&2]{println!("{}",x);}}"#,
        "35",
    );
}
#[test]
fn range_cursor_keeps_all_cell_reads() {
    let events=execute("use std::collections::BTreeMap;fn main(){let mut m=BTreeMap::new();m.insert(1,10);m.insert(2,20);let mut it=m.range(..);it.next();}").unwrap();
    let cursor = events
        .iter()
        .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="it"))
        .unwrap();
    let cells = &cursor.flow.as_ref().unwrap().data.cells;
    let reads: Vec<_> = cells
        .iter()
        .map(|origins| match &events[origins[0].step - 1].action {
            Action::ArrayRead { value, .. } => *value,
            _ => panic!("expected read"),
        })
        .collect();
    assert_eq!(reads, [1, 10, 2, 20]);
}

#[test]
fn peek_can_be_copied_or_cloned_without_popping() {
    for adapter in ["copied", "cloned"] {
        check(
            &format!(
                r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){{let mut h=BinaryHeap::new();h.push(Reverse(3));let Reverse(x)=h.peek().{adapter}().unwrap();println!("{{}} {{}}",x,h.len());let mut p=BinaryHeap::new();p.push(Reverse((1,2)));let Reverse((a,b))=p.peek().{adapter}().unwrap();println!("{{}} {{}}",a,b);}}"#
            ),
            "3 11 2",
        );
    }
}

#[test]
fn plain_and_character_heap_peeks_copy_the_top() {
    check(
        r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(4);let x=h.peek().copied().unwrap();println!("{}",x);let mut c=BinaryHeap::new();c.push(Reverse(('z',7)));let Reverse((ch,i))=c.peek().cloned().unwrap();println!("{} {}",ch,i);}"#,
        "4z 7",
    );
}

#[test]
fn stored_character_heap_peek_keeps_borrowed_fields() {
    check(
        r#"use std::collections::BinaryHeap;use std::cmp::Reverse;fn main(){let mut h=BinaryHeap::new();h.push(Reverse(('a',1)));let top=h.peek();let Reverse((c,i))=top.unwrap();println!("{} {}",*c,*i);let Reverse((ch,n))=h.peek().unwrap();println!("{} {}",*ch,*n);}"#,
        "a 1a 1",
    );
}

#[test]
fn empty_btree_retains_ordered_keys_and_set_values() {
    check(
        r#"use std::collections::{BTreeMap,BTreeSet};fn main(){let mut m=BTreeMap::new();m.entry(1).or_insert(BTreeSet::new()).insert(1);m.remove(&1);let mut v=m.clone();v.entry(2).or_default().insert(5);v.entry(2).or_default().insert(3);v.entry(1).or_default().insert(7);for (&k,s) in v.range(..){println!("{} {}",k,s.len());}for x in &v[&2]{println!("{}",x);}}"#,
        "1 12 235",
    );
}
