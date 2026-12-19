use algovision_trace::{Action, Event};
use rust_engine::{execute, execute_with_change, Change, Replacement};
fn output(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|e| {
            if let Action::Output { text } = &e.action {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect()
}
fn change(step: usize, name: &str, value: i64) -> Change {
    Change {
        step,
        scope: 0,
        name: name.into(),
        index: None,
        value: Replacement::Int(value),
    }
}
#[test]
fn only_at_requested_iteration() {
    let src = "fn main(){let mut x=0;for i in 0..3 {\nx+=1;println!(\"{x}\");}}";
    let a = execute(src).unwrap();
    let step = a
        .iter()
        .filter(|e| e.at.line == 2 && matches!(e.action, Action::LineExecuted) && e.at.column == 1)
        .nth(1)
        .unwrap()
        .step;
    let b = execute_with_change(src, "", Some(change(step, "x", 10))).unwrap();
    assert_eq!(output(&a), ["1", "2", "3"]);
    assert_eq!(output(&b), ["1", "11", "12"]);
    assert!(matches!(b[step].action, Action::VariableChanged { .. }));
    assert!(b[step + 1]
        .flow
        .as_ref()
        .unwrap()
        .data
        .inputs
        .iter()
        .any(|o| o.step == step + 1));
}
#[test]
fn bool_and_array_changes_and_rejections() {
    let src = "fn main(){let flag=true;let a=[1,2];\nif flag { println!(\"{}\",a[1]); }}";
    let e = execute(src).unwrap();
    let step = e.iter().find(|e| e.at.line == 2).unwrap().step;
    let array = |index| Change {
        index: Some(index),
        ..change(step, "a", 7)
    };
    assert_eq!(
        output(&execute_with_change(src, "", Some(array(1))).unwrap()),
        ["7"]
    );
    let large = Change {
        value: Replacement::Decimal("18446744073709551615".into()),
        ..array(1)
    };
    assert_eq!(
        output(&execute_with_change(src, "", Some(large)).unwrap()),
        ["18446744073709551615"]
    );
    let flag = Change {
        value: Replacement::Bool(false),
        ..change(step, "flag", 0)
    };
    assert!(output(&execute_with_change(src, "", Some(flag)).unwrap()).is_empty());
    for bad in [
        array(2),
        change(step, "flag", 1),
        change(0, "a", 0),
        change(2, "flag", 0),
        Change {
            scope: 10,
            ..array(0)
        },
        Change {
            value: Replacement::Decimal("18446744073709551616".into()),
            ..array(0)
        },
    ] {
        assert!(execute_with_change(src, "", Some(bad)).is_err());
    }
}
#[test]
fn respect_shadowing() {
    let src = "fn main(){ let x=8;if true {let x=2;\nprintln!(\"{x}\");}println!(\"{x}\");}";
    let e = execute(src).unwrap();
    let at = e.iter().find(|e| e.at.line == 2).unwrap();
    assert!(execute_with_change(src, "", Some(change(at.step, "x", 4))).is_err());
    let patch = Change {
        scope: at.scope,
        ..change(at.step, "x", 4)
    };
    assert_eq!(
        output(&execute_with_change(src, "", Some(patch)).unwrap()),
        ["4", "8"]
    );
}

#[test]
fn substitute_typed_cells_and_strings() {
    for (init, expr, i, input, want) in [
        ("String::from(\"a\")", "x", None, "  猫", "  猫"),
        ("'a'", "x", None, "🦀", "🦀"),
        ("vec![vec![1,2],vec![3,4]]", "x[1][0]", Some(2), "9", "9"),
        ("(2,3)", "x.1", Some(1), "7", "7"),
        ("vec!['x','y']", "x[0]", Some(0), "あ", "あ"),
        (
            "VecDeque::new();x.push_back((2,3))",
            "x.pop_front().unwrap().1",
            Some(1),
            "7",
            "7",
        ),
        ("HashMap::new();x.insert(2,3)", "x[&2]", Some(1), "7", "7"),
    ] {
        let src = format!("fn main(){{let mut x={init};\nprintln!(\"{{}}\",{expr});}}");
        let events = execute(&src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        let step = events.iter().find(|e| e.at.line == 2).unwrap().step;
        let patch = Change {
            index: i,
            value: Replacement::Decimal(input.into()),
            ..change(step, "x", 0)
        };
        let out =
            execute_with_change(&src, "", Some(patch)).unwrap_or_else(|e| panic!("{src} {e:?}"));
        assert_eq!(output(&out), [want], "{src}");
    }
}
