use algovision_trace::{Action, Event};
use rust_engine::execute;

fn sources(e: &Event) -> Vec<usize> {
    e.flow
        .as_ref()
        .unwrap()
        .data
        .inputs
        .iter()
        .map(|i| i.step)
        .collect()
}
fn named<'a>(events: &'a [Event], n: &str) -> &'a Event {
    events
        .iter()
        .find(|e| matches!(&e.action, Action::VariableDeclared{name,..} if name==n))
        .unwrap()
}
#[test]
fn distinct_same_line_expressions() {
    let events = execute("fn main(){let a=10;let b=20;let c=a+b;let d=c*2;}").unwrap();
    let c = named(&events, "c");
    assert_eq!(sources(c), [2, 4]);
    assert_eq!(
        c.flow.as_ref().unwrap().data.expression.as_deref(),
        Some("a+b")
    );
    assert_eq!(sources(named(&events, "d")), [c.step]);
}
#[test]
fn scopes_and_short_circuit() {
    let events =
        execute("fn main(){let x=1;let unused=true;if true || unused {let x=2;let y=x;}let z=x;}")
            .unwrap();
    let y = named(&events, "y");
    let guard = y.flow.as_ref().unwrap().guard.unwrap();
    assert!(sources(&events[guard - 1]).is_empty());
    assert_ne!(sources(y), [2]);
    assert_eq!(sources(named(&events, "z")), [2]);
    assert_eq!(named(&events, "z").flow.as_ref().unwrap().guard, None);
}
#[test]
fn cell_versions_survive_swap_and_removal() {
    let events =
        execute("fn main(){let mut v=vec![0,1,2];v[1]=7;v.swap(1,2);v.remove(0);let z=v[1];}")
            .unwrap();
    let read = &events[sources(named(&events, "z"))[0] - 1];
    let swap = &events[sources(read)[0] - 1];
    assert!(matches!(swap.action, Action::ArraySwap { .. }));
    assert_eq!(swap.flow.as_ref().unwrap().data.inputs[1].step, 4);
    assert_eq!(read.flow.as_ref().unwrap().data.inputs[0].index, Some(2));
}
#[test]
fn nested_calls_and_argument_isolation() {
    let events =
        execute("fn f(x:i32,y:i32)->i32{x} fn main(){let a=1; let b=2;let c=a+f(f(b,a),b);}")
            .unwrap();
    let c = named(&events, "c");
    let inputs = sources(c);
    assert_eq!(inputs.len(), 2);
    assert_eq!(inputs[0], 2);
    let ret = &events[inputs[1] - 1];
    let param = ret.flow.as_ref().unwrap().data.inputs[0];
    assert_eq!(param.arg, Some(0));
    let args = &events[param.step - 1].flow.as_ref().unwrap().args;
    assert_eq!(args[1].inputs[0].step, 4);
    assert!(matches!(
        events[args[0].inputs[0].step - 1].action,
        Action::FunctionReturned { .. }
    ));
}
#[test]
fn mutable_copyback_points_at_callee() {
    let events =
        execute("fn add(n:&mut i32){*n+=1;} fn main(){let mut a=4;add(&mut a);let b=a;}").unwrap();
    let copy = &events[sources(named(&events, "b"))[0] - 1];
    let write = &events[sources(copy)[0] - 1];
    assert!(matches!(&write.action,Action::VariableChanged{name,..} if name=="n"));
    let borrow = events[sources(write)[0] - 1].flow.as_ref().unwrap().args[0]
        .borrow
        .as_ref()
        .unwrap();
    assert!(borrow.mutable);
    assert_eq!(borrow.name, "a");
}

#[test]
fn swap_keeps_computed_indices_separate_from_values() {
    let events =
        execute("fn main(){let mut v=vec![9,8,7];let i=0;let j=1;v.swap(i,j+1);}").unwrap();
    let swap = events
        .iter()
        .find(|e| matches!(e.action, Action::ArraySwap { .. }))
        .unwrap();
    let data = &swap.flow.as_ref().unwrap().data;
    assert_eq!(
        data.inputs.iter().map(|o| o.index).collect::<Vec<_>>(),
        [Some(2), Some(0)]
    );
    assert_eq!(
        data.indices.iter().map(|o| o.step).collect::<Vec<_>>(),
        [named(&events, "i").step, named(&events, "j").step]
    );
}

#[test]
fn repeated_rows_snapshot_versions_after_removal_and_swap() {
    let events = execute(
        "fn main(){let mut r=vec![1,2,3,4];r.remove(0);r.swap(0,1);let m=vec![(r);2];r[2]=0;}",
    )
    .unwrap();
    let created = |n: &str| {
        events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name==n))
            .unwrap()
    };
    let swap = events
        .iter()
        .find(|e| matches!(e.action, Action::ArraySwap { .. }))
        .unwrap();
    let cells = &created("m").flow.as_ref().unwrap().data.cells;
    assert_eq!(cells.len(), 6);
    assert_eq!(cells[..3], cells[3..]);
    assert_eq!(cells[0][0].step, swap.step);
    assert_eq!(cells[1][0].index, Some(1));
    assert_eq!(cells[2][0].step, created("r").step);
    assert_eq!(cells[2][0].index, Some(3));
}

#[test]
fn repeated_returned_row_uses_return_step_before_writeback() {
    let events=execute("fn row(x:&mut i32)->Vec<i32>{*x+=1;vec![*x,7]} fn main(){let mut n=1;let m=vec![(row(&mut n));2];}").unwrap();
    let ret = events
        .iter()
        .find(|e| matches!(e.action, Action::FunctionReturned { .. }))
        .unwrap();
    assert!(matches!(
        events[ret.step].action,
        Action::VariableChanged { .. }
    ));
    let matrix = events
        .iter()
        .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name=="m"))
        .unwrap();
    let cells = &matrix.flow.as_ref().unwrap().data.cells;
    assert_eq!(cells.len(), 4);
    for (i, cell) in cells.iter().enumerate() {
        assert_eq!(cell.len(), 1);
        assert_eq!(cell[0].step, ret.step);
        assert_eq!(cell[0].index, Some(i % 2));
    }
}

#[test]
fn nested_matrix_indices_are_local_to_each_read() {
    let events=execute("fn main(){let a=vec![vec![2,3],vec![5,7]];let p=vec![1,0];let i=0;let j=1;let x=j+a[p[i]][j];}").unwrap();
    let reads: Vec<_> = events
        .iter()
        .filter(|e| matches!(e.action, Action::ArrayRead { .. }))
        .collect();
    let indices = |e: &Event| {
        e.flow
            .as_ref()
            .unwrap()
            .data
            .indices
            .iter()
            .map(|o| o.step)
            .collect::<Vec<_>>()
    };
    let i = named(&events, "i").step;
    let j = named(&events, "j").step;
    assert_eq!(indices(reads[0]), [i]);
    assert_eq!(indices(reads[1]), [i, reads[0].step, j]);
    assert_eq!(
        sources(named(&events, "x")),
        [j, i, reads[0].step, reads[1].step]
    );
    assert_eq!(
        reads[1].flow.as_ref().unwrap().data.inputs[0].index,
        Some(3)
    );
}
#[test]
fn map_lookup_and_removal_keep_only_their_own_addresses() {
    let events=execute("fn main(){let mut m=HashMap::new();m.insert(1,9);let mut a=vec![4,8];let k=1;let i=0;let x=3+m[&k]+*m.get(&k).unwrap()+a.remove(i);}").unwrap();
    let reads: Vec<_> = events
        .iter()
        .filter(|e| {
            matches!(
                e.action,
                Action::ArrayRead { .. } | Action::ArrayRemove { .. }
            )
        })
        .collect();
    assert_eq!(reads.len(), 3);
    for (e, name) in reads.iter().zip(["k", "k", "i"]) {
        let data = &e.flow.as_ref().unwrap().data;
        assert_eq!(data.indices.len(), 1);
        assert_eq!(data.indices[0].step, named(&events, name).step);
    }
}

#[test]
fn match_value_keeps_selected_arm_and_enclosing_guard() {
    let events = execute("fn main(){let x=1;if true{let y=match x {0=>9,_=>7};let z=3;}}").unwrap();
    let conditions: Vec<_> = events
        .iter()
        .filter_map(|e| match e.action {
            Action::ConditionEvaluated { result: true } => Some(e.step),
            _ => None,
        })
        .collect();
    let [outer, selected] = conditions.as_slice() else {
        panic!("expected if and match")
    };
    let y = named(&events, "y");
    assert_eq!(sources(y), [named(&events, "x").step, *selected]);
    assert_eq!(y.flow.as_ref().unwrap().guard, Some(*outer));
    let z = named(&events, "z");
    assert!(sources(z).is_empty());
    assert_eq!(z.flow.as_ref().unwrap().guard, Some(*outer));
}

#[test]
fn tuple_array_read_tracks_its_own_row_index() {
    let events = execute(
        "fn main(){let pairs=[(3,4),(5,6)];let i=1;let j=0;let x=j+pairs[i].0+pairs[j].1;}",
    )
    .unwrap();
    let i = named(&events, "i").step;
    let j = named(&events, "j").step;
    let reads: Vec<_> = events
        .iter()
        .filter(|e| matches!(e.action, Action::ArrayRead { .. }))
        .collect();
    assert_eq!(reads.len(), 2);
    for (read, row, cell) in [(reads[0], i, 2), (reads[1], j, 1)] {
        let data = &read.flow.as_ref().unwrap().data;
        assert_eq!(
            data.indices.iter().map(|o| o.step).collect::<Vec<_>>(),
            [row]
        );
        assert_eq!(data.inputs.len(), 1);
        assert_eq!(data.inputs[0].index, Some(cell));
    }
    assert_eq!(
        sources(named(&events, "x")),
        [j, i, reads[0].step, reads[1].step]
    );
}

#[test]
fn repeated_planes_snapshot_individual_writes() {
    let events =
        execute("fn main(){let mut m=vec![vec![1,2];2];m[0][1]=7;let cube=vec![m;2];}").unwrap();
    let created = |n: &str| {
        events
            .iter()
            .find(|e| matches!(&e.action,Action::ArrayCreated{name,..} if name==n))
            .unwrap()
    };
    let write = events
        .iter()
        .find(|e| matches!(e.action, Action::ArrayWrite { .. }))
        .unwrap();
    let cells = &created("cube").flow.as_ref().unwrap().data.cells;
    assert_eq!(cells.len(), 8);
    assert_eq!(cells[..4], cells[4..]);
    assert_eq!(cells[0][0].step, created("m").step);
    assert_eq!(cells[1][0].step, write.step);
    assert_eq!(cells[3][0].index, Some(3));
}
