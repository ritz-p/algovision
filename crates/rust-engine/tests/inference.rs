use algovision_trace::{Action, Event, ViewHint};
use rust_engine::execute;
const GRAPH: &str = include_str!("../../../examples/dijkstra.rs");
const ASTAR: &str = include_str!("../../../examples/astar.rs");
const MAZE: &str = include_str!("../../../examples/astar_maze.rs");

fn hint<'a>(events: &'a [Event], var: &str) -> Option<&'a ViewHint> {
    events.iter().find_map(|e| match &e.action {
        Action::ArrayCreated { name, hint, .. } if name == var => hint.as_ref(),
        _ => None,
    })
}
fn result(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|e| match &e.action {
            Action::Output { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}
#[test]
fn same_graph_different_orders() {
    for (src, order) in [
        (GRAPH, vec![0, 1, 2, 3, 4, 5, 6]),
        (ASTAR, vec![0, 2, 4, 6]),
    ] {
        let events = execute(src).expect("weighted graph");
        let view = hint(&events, "edges").expect("graph");
        assert_eq!(view.mode, "graph");
        assert_eq!(view.fields["distance"], "dist");
        assert_eq!(view.fields.contains_key("estimate"), src == ASTAR);
        let mut visits = vec![];
        let mut path = vec![];
        for e in &events {
            if let Action::ArrayWrite {
                name,
                index,
                value: Some(v),
            } = &e.action
            {
                if name == "seen" {
                    visits.push(*index)
                }
                if name == "path" {
                    path.push(*v)
                }
            }
        }
        assert_eq!(visits, order);
        assert_eq!(path, [6, 4, 2, 0]);
        assert_eq!(result(&events), ["最短距離 = 7"]);
    }
}
#[test]
fn edited_costs_and_unreachable_goal() {
    for src in [GRAPH, ASTAR] {
        let edited = src
            .replace("[0,2,4,0,0,0,0]", "[0,2,8,0,0,0,0]")
            .replace("[4,0,0,0,1,3,0]", "[8,0,0,0,1,3,0]");
        assert_eq!(
            result(&execute(&edited).expect("edited")),
            ["最短距離 = 11"]
        );
        let blocked = src.replace("[0,2,4,0,0,0,0]", "[0,0,0,0,0,0,0]");
        assert_eq!(
            result(&execute(&blocked).expect("no path")),
            ["最短距離 = -1"]
        );
    }
    let maze = execute(MAZE).expect("maze");
    assert_eq!(hint(&maze, "wall").expect("overlay").mode, "maze");
    assert_eq!(result(&maze), ["最短距離 = 10"]);
    assert_eq!(
        result(&execute(&MAZE.replace("[0,0,0,1,0,0,0]", "[1,0,0,1,0,0,0]")).expect("wall")),
        ["最短距離 = -1"]
    );
}
#[test]
fn inference_is_independent_of_naming() {
    let src = ASTAR
        .replace("edges", "links")
        .replace("dist", "prices")
        .replace("open", "pending")
        .replace("estimate", "lower_bound")
        .replace("seen", "done")
        .replace("prev", "parent")
        .replace("path", "route");
    let events = execute(&src).expect("renamed identifiers");
    let h = hint(&events, "links").expect("graph");
    for (role, var) in [
        ("distance", "prices"),
        ("estimate", "lower_bound"),
        ("frontier", "pending"),
        ("seen", "done"),
        ("path", "route"),
    ] {
        assert_eq!(h.fields[role], var)
    }
    let src = "fn main(){ let mut x=vec![]; x.push(2); x.pop(); }";
    let s = execute(src).expect("push pop");
    assert_eq!(hint(&s, "x").expect("stack").mode, "stack");
    let q = execute(&src.replace("pop()", "remove(0)")).expect("push remove");
    assert_eq!(hint(&q, "x").expect("queue").mode, "queue");
}
#[test]
fn decline_ambiguous_evidence() {
    for code in [
        "let mut queue=vec![3];if false {queue.push(4);}queue.pop();",
        "let mut queue=vec![3];queue.push(4); if false {queue.remove(0);}",
        "let mut queue=vec![3];queue.push(4);queue.remove(0);queue.pop();",
        "let mut queue=vec![3];queue.push(4);queue.remove(1);",
        "let mut queue=vec![3];queue.push(4);queue.pop();if true{let queue=vec![0];}",
        "let queue=vec![1,2,3];println!(\"queue.push(0)\");",
    ] {
        let events = execute(&format!("fn main(){{{code}}}")).expect("ambiguous");
        assert!(hint(&events, "queue").is_none(), "{code}");
    }
    let matrix = execute("fn main(){let edges=[[0,1],[1,0]];let i=0;let j=1;let a=edges[i][j];}")
        .expect("matrix");
    assert_eq!(hint(&matrix, "edges").expect("grid").mode, "grid");
}
#[test]
fn lower_bound_uses_both_bounds_without_an_equality_test() {
    let src = "fn main(){let a=[1,3,5,7,9]; let key=7; let mut left=0; let mut right=a.len();
 while left<right {let m=(left+right)/2; if a[m]<key {left=m+1;} else {right=m;}}}";
    let events = execute(src).expect("lower bound");
    let v = hint(&events, "a").expect("binary search");
    assert_eq!(v.fields["range"], "left,right");
    assert_eq!(v.fields["current"], "m");
    assert!(!v.fields.contains_key("found"));
}
