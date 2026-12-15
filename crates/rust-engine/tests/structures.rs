use algovision_trace::Action;
use rust_engine::execute;
fn run(src: &str) -> Vec<String> {
    execute(src)
        .expect("valid code")
        .into_iter()
        .filter_map(|e| {
            if let Action::Output { text } = e.action {
                Some(text)
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn searches() {
    let src = include_str!("../../../examples/binary.rs");
    assert_eq!(run(src), ["位置 = 6"]);
    assert_eq!(
        run(&src.replace("key = 24", "key = 29")),
        ["見つかりません"]
    );
    assert_eq!(
        run(include_str!("../../../examples/linear.rs")),
        ["位置 = 4"]
    );
    assert_eq!(run(include_str!("../../../examples/tree.rs")), ["位置 = 9"]);
}
#[test]
fn lifo_fifo() {
    assert_eq!(
        run(include_str!("../../../examples/stack.rs")),
        ["50", "40", "30", "20", "10"]
    );
    assert_eq!(
        run(include_str!("../../../examples/queue.rs")),
        ["10", "20", "30", "40", "50"]
    );
}
#[test]
fn traversals() {
    assert_eq!(
        run(include_str!("../../../examples/bfs.rs")),
        ["[6, 4, 1, 0]"]
    );
    assert_eq!(
        run(include_str!("../../../examples/dfs.rs")),
        ["[0, 2, 5, 4, 1, 3]"]
    );
    let maze = include_str!("../../../examples/maze.rs");
    assert_eq!(run(maze), ["最短距離 = 10"]);
    assert_eq!(
        run(&maze.replace("[0,0,0,1,0,0,0]", "[1,0,0,1,0,0,0]")),
        ["最短距離 = -1"]
    );
}
#[test]
fn matrix() {
    let dp = include_str!("../../../examples/knapsack.rs");
    assert_eq!(run(dp), ["採用品の添字 = [3, 1]", "最大価値 = 12"]);
    assert_eq!(
        run(&dp.replace("cap = 8", "cap = 4")),
        ["採用品の添字 = [2]", "最大価値 = 5"]
    );
    assert_eq!(
        run(r#"fn main(){let mut a=[[1,2,3],[4,5,6]];a[1][2]+=4;println!("{:?}",a);}"#),
        ["[[1, 2, 3], [4, 5, 10]]"]
    );
}
#[test]
fn invalid_dimensions() {
    for body in [
        "let a=[[1],[1,2]];",
        "let a=[[0;1024];2];",
        "let mut a=[[0;2];2];a[0][2]=1;",
        "let a=[[1]];let x=a[1][0];",
        "let mut q=vec![];q.remove(0);",
    ] {
        assert!(execute(&format!("fn main(){{{body}}}")).is_err(), "{body}")
    }
}
