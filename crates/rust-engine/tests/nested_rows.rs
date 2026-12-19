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
fn nested_rows_1() {
    check(
        r##"fn main(){let mut v=vec![]; let row=vec![3usize,4]; v.push(row); println!("{}",v[0][1]);}"##,
        "4",
    );
}
#[test]
fn nested_rows_2() {
    check(
        r##"fn main(){let mut v=vec![]; let a=vec![3,4]; v.push((1,a)); println!("{}",v[0].1[1]);}"##,
        "4",
    );
}
#[test]
fn nested_rows_3() {
    check(
        r##"fn main(){let mut a=vec![vec![0;2];2]; a[1]=vec![1,2]; println!("{}",a[1][1]);}"##,
        "2",
    );
}
#[test]
fn nested_rows_4() {
    check(
        r##"fn main(){let mut v=vec![vec![1,2]];let last=v[0].pop().unwrap();println!("{}",last);}"##,
        "2",
    );
}
#[test]
fn nested_rows_5() {
    check(
        r##"fn main(){let a=vec![vec![1,2]]; println!("{}",a[0].contains(&2));}"##,
        "true",
    );
}
#[test]
fn nested_rows_6() {
    check(
        r##"fn main(){let mut seen=vec![vec![vec![false;2];2];2];seen[1][1][0]=true;println!("{}",seen[1][1][0]);}"##,
        "true",
    );
}
#[test]
fn nested_rows_7() {
    check(
        r##"fn main(){let a=vec![(0,false);4];println!("{}",a[1].1);}"##,
        "false",
    );
}
#[test]
fn nested_rows_8() {
    check(
        r##"fn main(){let mut a=vec![None;3];a[1]=Some(true);println!("{}",a[1].unwrap());}"##,
        "true",
    );
}
#[test]
fn nested_rows_9() {
    check(
        r##"fn main(){use std::collections::HashSet;let mut v=vec![];let mut s=HashSet::new();s.insert(1);v.push(s);println!("{}",v[0].contains(&1));}"##,
        "true",
    );
}
#[test]
fn nested_rows_10() {
    check(
        r##"fn main(){use std::collections::HashMap;let mut v=vec![];let mut m=HashMap::new();m.insert(1,2);v.push(m);println!("{}",v[0][&1]);}"##,
        "2",
    );
}
#[test]
fn nested_rows_11() {
    check(
        r##"fn main(){let mut v=vec!["b".to_string(),"a".to_string()];v.sort();println!("{}",v[0]);}"##,
        "a",
    );
}
#[test]
fn nested_rows_12() {
    check(
        r##"fn main(){let mut v=vec![vec![];2];v[0].push(1);v[0].insert(0,2); v[0].sort_by(|a,b|a.cmp(b));println!("{}",v[0][0]);}"##,
        "1",
    );
}
#[test]
fn nested_rows_13() {
    check(
        r##"fn main(){let mut v=vec![];v.push(vec![1,2]);v.push(vec![3]);for row in v{println!("{}",row[0]);}}"##,
        "13",
    );
}
#[test]
fn nested_rows_14() {
    check(
        r##"fn main(){let mut rows=vec![vec![];2];rows[0].push((2,true));for (x,b) in &rows[0]{if *b {println!("{}",x);}}}"##,
        "2",
    );
}

#[test]
fn pop_row_and_sum() {
    check(
        r#"fn main(){let mut rows=vec![vec![];2];rows[0].push(2);rows[0].push(4);println!("{}",rows[0].iter().sum::<usize>());while let Some(v)=rows[0].pop(){println!("{}",v);}}"#,
        "642",
    );
    check(
        r#"fn main(){let a=vec![vec![1,2]];let i=1;println!("{}",a[0].contains(&(&i+1)));}"#,
        "true",
    );
}
#[test]
fn fixed_outer_and_fixed_inner() {
    check(
        r#"fn main(){let mut a=[vec![1,2]];a[0].pop();a[0].insert(0,4);a[0]=vec![9];println!("{}",a[0][0]);}"#,
        "9",
    );
    assert!(execute("fn main(){let mut a=vec![[1,2]];a[0].pop();}").is_err());
}
#[test]
fn sort_bool_row_and_repeat_tuple() {
    check(
        r#"fn main(){let mut a=vec![vec![false,true]];a[0].sort_by_key(|b| !*b);println!("{}",a[0][0]);a[0].sort_by(|a,b|a.cmp(b));let t=(0,false);let b=vec![t;4];println!("{} {}",a[0][0],b[3].1);}"#,
        "truefalse false",
    );
}

#[test]
fn empty_rows_keep_type_and_untouched_origins() {
    check(
        r#"fn main(){let mut a=vec![vec![true]];a[0]=vec![];a[0].push(false);println!("{}",a[0][0]);let mut c=vec![vec!['x']];c[0]=vec![];c[0].push('z');println!("{}",c[0][0]);}"#,
        "falsez",
    );
    let events=execute("fn main(){let mut rows=vec![vec![1],vec![2]];let new=vec![3,4];rows[0]=new;let x=rows[1][0];}").unwrap();
    let created = |n: &str| {
        events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name==n))
            .unwrap()
            .step
    };
    let cells = &events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="rows"))
        .unwrap()
        .flow
        .as_ref()
        .unwrap()
        .data
        .cells;
    assert_eq!(
        (cells[2][0].step, cells[2][0].index),
        (created("rows"), Some(1))
    );
    assert_eq!(cells[0][0].step, created("new"));
}

#[test]
fn empty_appends_and_row_permutations() {
    check(
        r#"fn main(){let mut rows=vec![];rows.push(vec![true]);rows.push(vec![]);rows[1].push(false);println!("{}",rows[1][0]);}"#,
        "false",
    );
    for op in ["reverse", "sort", "sort_unstable"] {
        let events = execute(&format!(
            "fn main(){{let mut rows=vec![vec![2,1]];rows[0].{op}();}}"
        ))
        .unwrap();
        let change = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="rows"))
            .unwrap();
        let cells = &change.flow.as_ref().unwrap().data.cells;
        assert_eq!((cells[0][0].index, cells[1][0].index), (Some(1), Some(0)));
    }
}

#[test]
fn append_rectangular_and_sort_origins() {
    check(
        r#"fn main(){let mut a=vec![vec![1,2]];a.push(vec![3,4]);a.push(vec![5]);println!("{} {}",a[1][1],a[2][0]);}"#,
        "4 5",
    );
    let events = execute("fn main(){let mut rows=vec![vec![2],vec![1]];rows.sort();}").unwrap();
    let change = events
        .iter()
        .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="rows"))
        .unwrap();
    assert_eq!(
        change.flow.as_ref().unwrap().data.cells[0][0].index,
        Some(1)
    );
}

#[test]
fn copying_a_row_preserves_only_its_own_cell_origins() {
    for op in ["clone", "to_vec"] {
        let events=execute(&format!("fn main(){{let mut rows=vec![];rows.push(vec![8]);rows.push(vec![1,2]);let copy=rows[1].{op}();}}")).unwrap();
        let copy = events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="copy"))
            .unwrap();
        let cells = &copy.flow.as_ref().unwrap().data.cells;
        assert_eq!(
            cells
                .iter()
                .map(|c| c.iter().map(|v| v.index).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            [vec![Some(1)], vec![Some(2)]],
            "{op}"
        );
    }
}

#[test]
fn pop_result_depends_on_removed_cell() {
    for init in ["vec![vec![1,2]]", "vec![];rows.push(vec![1,2])"] {
        let events = execute(&format!(
            "fn main(){{let mut rows={init};let last=rows[0].pop().unwrap();}}"
        ))
        .unwrap();
        let last = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="last"))
            .unwrap();
        let flow = &last.flow.as_ref().unwrap().data;
        assert_eq!(
            flow.inputs.iter().map(|v| v.index).collect::<Vec<_>>(),
            [Some(1)]
        );
        assert!(flow.cells.is_empty());
    }
}
#[test]
fn first_insert_sets_empty_row_type() {
    check(
        r#"fn main(){let mut rows=vec![vec![];2];rows[0].insert(0,true);println!("{}",rows[0][0]);let mut a=vec![vec![];2];a[1].insert(0,'猫');println!("{}",a[1][0]);}"#,
        "true猫",
    );
    assert!(
        execute("fn main(){let mut a=vec![vec![];2];a[0].insert(0,1);a[1].insert(0,true);}")
            .is_err()
    );
}

#[test]
fn first_nonempty_assignment_sets_row_type() {
    check(
        r#"fn main(){let mut rows=vec![vec![];2];rows[0]=vec![true];rows[1].insert(0,false);println!("{} {}",rows[0][0],rows[1][0]);let mut chars=vec![vec![];2];chars[1]=vec!['あ'];chars[0].push('文');println!("{}{}",chars[0][0],chars[1][0]);}"#,
        "true false文あ",
    );
    for src in [
        "fn main(){let mut v=vec![vec![];2];v[0]=vec![1];v[1]=vec![true];}",
        "fn main(){let mut v=vec![vec![];2];v[0]=vec![true];v[1]=vec!['x'];}",
        "fn main(){let mut v:Vec<Vec<u32>>=vec![vec![];2];v[0]=vec![true];}",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
}

#[test]
fn row_contains_records_scalar_dependencies() {
    for init in ["vec![vec![1,2,3]]", "vec![];rows.push(vec![1,2,3])"] {
        let events = execute(&format!(
            "fn main(){{let mut rows={init};let needle=2;let found=rows[0].contains(&needle);}}"
        ))
        .unwrap();
        let found = events
            .iter()
            .find(|e| matches!(&e.action, Action::VariableDeclared{name,..} if name=="found"))
            .unwrap();
        let flow = &found.flow.as_ref().unwrap().data;
        let reads: Vec<_> = flow
            .inputs
            .iter()
            .filter_map(|v| {
                events.iter().find_map(|e| match &e.action {
                    Action::ArrayRead { name, index, .. } if e.step == v.step && name == "rows" => {
                        Some(*index)
                    }
                    _ => None,
                })
            })
            .collect();
        assert_eq!(reads, [0, 1]);
        assert!(flow.cells.is_empty());
        assert!(flow
            .inputs
            .iter()
            .any(|v| events.iter().any(|e| e.step == v.step
                && matches!(&e.action,Action::VariableDeclared{name,..} if name=="needle"))));
    }
}

#[test]
fn named_row_append_keeps_separate_origins() {
    for init in ["vec![]", "vec![vec![];1]"] {
        let events = execute(&format!(
            "fn main(){{let mut rows={init};let mut row=vec![1,2];row[1]=3;rows.push(row);}}"
        ))
        .unwrap();
        let original = events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="row"))
            .unwrap();
        let write = events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayWrite{name,..} if name=="row"))
            .unwrap();
        let change = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="rows"))
            .unwrap();
        let cells = &change.flow.as_ref().unwrap().data.cells;
        assert_eq!(
            (cells[0][0].step, cells[1][0].step),
            (original.step, write.step)
        );
    }
}
#[test]
fn row_pop_loop_guards_only_its_body() {
    let events = execute(
        "fn main(){let mut rows=vec![vec![1]];while let Some(x)=rows[0].pop(){let y=1;}let z=0;}",
    )
    .unwrap();
    let guard = events
        .iter()
        .find(|e| matches!(e.action, Action::ConditionEvaluated { result: true }))
        .unwrap()
        .step;
    let dependency = |n: &str| {
        events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name==n))
            .unwrap()
            .flow
            .as_ref()
            .unwrap()
            .guard
    };
    assert_eq!(dependency("y"), Some(guard));
    assert_eq!(dependency("z"), None);
}
#[test]
fn light_profile_keeps_resized_rows() {
    let report = rust_engine::run_profile(
        "fn main(){let mut rows=vec![vec![1,2],vec![3,4]];rows[0].pop();for _ in 0..300{let n=1;}rows[0].pop();}",
        "",
        rust_engine::Config {
            light: true,
            ..Default::default()
        },
    )
    .unwrap();
    let a = report.arrays.iter().find(|a| a.name == "rows").unwrap();
    assert_eq!(a.data, [3, 4]);
    assert_eq!(a.row_offsets.as_deref(), Some(&[0, 0, 2][..]));
    assert!(report
        .checkpoints
        .iter()
        .flat_map(|c| &c.arrays)
        .any(|a| a.name == "rows" && a.row_offsets.as_deref() == Some(&[0, 1, 3][..])));
}

#[test]
fn light_profile_keeps_char_and_bool_rows() {
    let report=rust_engine::run_profile("fn main(){let mut flags=vec![vec![];2];flags[0]=vec![true];let mut letters=vec![vec![];2];letters[1].insert(0,'猫');}","",rust_engine::Config{light:true,..Default::default()}).unwrap();
    let flags = report.arrays.iter().find(|a| a.name == "flags").unwrap();
    let letters = report.arrays.iter().find(|a| a.name == "letters").unwrap();
    assert!(flags.bools && letters.chars);
    assert_eq!(flags.row_offsets.as_deref(), Some(&[0, 1, 1][..]));
    assert_eq!(letters.row_offsets.as_deref(), Some(&[0, 0, 1][..]));
}

#[test]
fn row_count_links_collection_without_reading_cells() {
    for init in ["vec![vec![1,2]]", "vec![vec![];2]"] {
        let events = execute(&format!(
            "fn main(){{let rows={init};let n=rows[0].iter().count();}}"
        ))
        .unwrap();
        let created = events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="rows"))
            .unwrap();
        let count = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="n"))
            .unwrap();
        assert!(count
            .flow
            .as_ref()
            .unwrap()
            .data
            .inputs
            .iter()
            .any(|o| o.step == created.step && o.index.is_none()));
        assert!(!events
            .iter()
            .any(|e| matches!(e.action, Action::ArrayRead { .. })));
    }
}

#[test]
fn inserted_cell_only_depends_on_its_value() {
    for init in ["vec![vec![0;32]]", "vec![];rows.push(vec![0;32])"] {
        let events = execute(&format!(
            "fn main(){{let mut rows={init};let n=99;let pos=1;rows[0].insert(pos,n);}}"
        ))
        .unwrap();
        let n = events
            .iter()
            .find(|e| matches!(&e.action,Action::VariableDeclared{name,..} if name=="n"))
            .unwrap();
        let change = events
            .iter()
            .rev()
            .find(|e| matches!(&e.action,Action::VariableChanged{name,..} if name=="rows"))
            .unwrap();
        let cells = &change.flow.as_ref().unwrap().data.cells;
        assert_eq!(
            cells[1].iter().map(|o| o.step).collect::<Vec<_>>(),
            [n.step]
        );
        assert_eq!((cells[0][0].index, cells[2][0].index), (Some(0), Some(1)));
    }
}
