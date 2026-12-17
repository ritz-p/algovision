use algovision_trace::Action;
#[test]
fn vector_record_methods_preserve_length_changes() {
    verify(
        r#"struct S {data: Vec<i32>, saved: Vec<usize>}
    impl S {
        fn add(&mut self,x:i32) { self.data.push(x); self.saved.push(self.data.len()); }
        fn undo(&mut self) { self.data.pop(); }
        fn count(&self) -> usize { self.data.len() }
    }
    fn main(){
        let mut s=S{data:vec![],saved:vec![]};
        s.add(5);s.add(9);s.undo();
        println!("{} {:?} {:?}",s.count(),s.data,s.saved);
    }"#,
        "",
        "1 [5] [1, 2]",
    );
    for src in [
        "fn push(a:&mut [i32]){a.push(1);}fn main(){let mut a=vec![0];push(&mut a);}",
        "struct S{data:Vec<i32>} impl S{fn add(&self){self.data.push(1);}}fn main(){let s=S{data:vec![0]};s.add();}",
    ] {
        assert!(rust_engine::execute(src).is_err());
    }
}
#[test]
fn vector_field_names_do_not_capture_user_bindings() {
    let source = r#"struct S { data: Vec<i32> }
    impl S {
        fn add(&mut self, self__data: i32) { self.data.push(self__data); }
    }
    fn main() {
        let s__data = vec![9];
        let mut s = S { data: vec![1] };
        s.add(2);
        println!("{:?} {:?}", s__data, s.data);
        {
            let s = S { data: vec![3] };
            println!("{:?} {:?}", s__data, s.data);
        }
        println!("{:?}", s.data);
    }"#;
    verify(source, "", "[9] [1, 2]\n[9] [3]\n[1, 2]");
    let events = rust_engine::execute(source).unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(&e.action, Action::ArrayCreated {name,..} if name == "s.data")));
    assert!(events
        .iter()
        .any(|e| matches!(&e.action, Action::ArrayCreated {name,..} if name == "s__data")));
    let report = run_profile(
        source,
        "",
        Config {
            light: true,
            variable: "s.data".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report
        .arrays
        .iter()
        .any(|a| a.name == "s.data" && a.data == [1, 2]));
    assert!(report
        .arrays
        .iter()
        .any(|a| a.name == "s__data" && a.data == [9]));
    assert!(!report.changes.is_empty());
    assert!(report.changes.iter().all(|change| change.2 == "s.data"));
}
#[test]
fn record_names_reserve_later_bindings_and_macro_inputs() {
    verify(
        r#"struct S { data: Vec<i32> }
        fn main() {
            let s = S { data: vec![1] };
            let __av_record_1 = 7;
            input! { s__data: usize }
            println!("{} {} {:?}", __av_record_1, s__data, s.data);
        }"#,
        "9",
        "7 9 [1]",
    );
}
#[test]
fn vector_record_methods_respect_pattern_scopes() {
    verify(
        r#"use std::collections::BinaryHeap;
        struct S { data: Vec<i32> }
        impl S {
            fn min(&self, x: i32) -> i32 { self.data[0].min(x) }
        }
        fn main() {
            let s = S { data: vec![100] };
            for s in 1..s.min(3) { println!("{}", s.min(5)); }
            let values = [1,2];
            let total = values.iter().map(|&s| s.min(5)).sum::<i32>();
            println!("{}", total);
            if let Some(s) = Some(3) { println!("{}", s.min(5)); }
            let mut heap = BinaryHeap::new();
            heap.push(2);
            while let Some(s) = heap.pop() { println!("{}", s.min(5)); }
            { let (s,x) = (1,5); println!("{}", s.min(x)); }
            { input! { s: usize } println!("{}", s.min(5)); }
            let m = match Some(4) { Some(s) => s.min(5), _ => 0 };
            println!("{} {}", m, s.min(5));
        }"#,
        "2",
        "1\n2\n3\n3\n2\n1\n2\n4 5",
    );
}
#[test]
fn vector_record_methods_clone_owned_snapshots() {
    verify(
        r#"struct S { data: Vec<i32> }
        impl S {
            fn snapshot(&self) -> Vec<i32> { self.data.clone() }
            fn extend(&mut self) -> Vec<i32> {
                let mut copy = self.data.clone();
                copy.push(8);
                self.data[0] = 9;
                copy
            }
        }
        fn main() {
            let mut s = S { data: vec![1, 2] };
            let mut first = s.snapshot();
            first[1] = 3;
            let second = s.extend();
            println!("{:?} {:?} {:?}", first, second, s.data);
        }"#,
        "",
        "[1, 3] [1, 2, 8] [9, 2]",
    );
    let slice = r#"fn copy(a: &[i32]) -> Vec<i32> { a.clone() }
        fn main() { let v = vec![1]; let result = copy(&v); }"#;
    assert!(rust_engine::execute(slice)
        .unwrap_err()
        .message
        .contains("複製"));
}
#[test]
fn shadowed_record_initializers_use_the_outer_fields() {
    verify(
        r#"struct S { a: Vec<i32>, b: Vec<i32> }
        fn main() {
            let s = S { a: vec![1], b: vec![2] };
            {
                let mut s = S { a: s.b.clone(), b: s.a.clone() };
                s.a.push(3);
                println!("{:?} {:?}", s.a, s.b);
            }
            println!("{:?} {:?}", s.a, s.b);
        }"#,
        "",
        "[2, 3] [1]\n[1] [2]",
    );
}
#[test]
fn weighted_rows_iterate_by_edge() {
    verify(
        r#"fn main() {
            let mut g = vec![vec![]; 2];
            g[0].push((1, 7));
            g[0].push((0, 4));
            for row in &g {
                println!("{} {:?}", row.len(), row);
                for &(to, cost) in row { println!("{} {}", to, cost); }
            }
        }"#,
        "",
        "2 [(1, 7), (0, 4)]\n1 7\n0 4\n0 []",
    );
}
#[test]
fn typed_vector_record_bindings() {
    verify(
        r#"struct S { data: Vec<i32> }
    impl S {
        fn first(&self) -> i32 { self.data[0] }
        fn push(&mut self, x: i32) { self.data.push(x); }
    }
    fn main() {
        let s: S = S { data: vec![7] };
        let mut t: S = S { data: vec![1] };
        t.push(s.first());
        println!("{:?} {:?}", s.data, t.data);
    }"#,
        "",
        "[7] [1, 7]",
    );
}
#[test]
fn replace_vector_field_in_method() {
    verify(
        r#"struct S { data: Vec<i32> }
    impl S {
        fn reset(&mut self) {
            self.data = vec![0; 3];
            self.data[1] = 7;
        }
        fn clear(&mut self) { (self.data) = vec![]; }
    }
    fn main() {
        let mut s = S { data: vec![1] };
        s.reset();
        println!("{:?}", s.data);
        s.clear();
        println!("{}", s.data.len());
        s.data = vec![9];
        println!("{:?}", s.data);
    }"#,
        "",
        "[0, 7, 0]\n0\n[9]",
    );
    let read_only = "struct S{data:Vec<i32>} impl S{fn reset(&self){self.data=vec![0;3];}}fn main(){let s=S{data:vec![1]};s.reset();}";
    assert!(rust_engine::execute(read_only).is_err());
}
#[test]
fn vector_fields_in_macro_arguments() {
    verify(
        r#"struct S { data: Vec<i32> }
    impl S {
        fn first(&self) -> i32 {
            let a = vec![self.data[0], self.data[1]];
            let b = vec![self.data[0]; self.data.len()];
            a[0] + b[1]
        }
    }
    fn main(){
        let s=S{data:vec![7,8]};
        let a=vec![s.first();s.data.len()];
        println!("{} {} {:?}",a[1],s.data[1],vec![s.data[0]]);
    }"#,
        "",
        "14 8 [7]",
    );
}
#[test]
fn records() {
    verify(
        r#"struct UnionFind { parent: Vec<usize>, size: Vec<usize> }
impl UnionFind {
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    fn unite(&mut self, a: usize, b: usize) {
        let x = self.find(a);
        let y = self.find(b);
        if x != y {
            self.parent[y] = x;
            self.size[x] += self.size[y];
        }
    }
}
fn main() {
    let mut uf = UnionFind { parent: vec![0, 1, 2, 3], size: vec![1; 4] };
    uf.unite(0, 1);
    uf.unite(2, 3);
    uf.unite(0, 2);
    let root = uf.find(3);
    println!("{} {:?}", root, uf.parent);
}"#,
        "",
        "0 [0, 0, 0, 0]",
    );
}
#[test]
fn checkpoint_agrees_with_exact_replay() {
    let source = "fn main(){let mut a=[0;4];for i in 0..3000{a[i%4]+=i;}}";
    let cfg = Config {
        light: true,
        interval: 200,
        variable: "missing".into(),
        ..Default::default()
    };
    let r = run_profile(source, "", cfg.clone()).unwrap();
    assert!(!r.checkpoints.is_empty() && r.checkpoints.len() <= 64);
    assert!(r.changes.is_empty());
    for c in r.checkpoints.iter().step_by(12) {
        let exact = run_profile(
            source,
            "",
            Config {
                at: c.steps,
                ..cfg.clone()
            },
        )
        .unwrap();
        assert_eq!(c.arrays[0].data, exact.arrays[0].data);
        assert_eq!(c.scalars, exact.scalars);
    }
}
#[test]
fn patterns_and_aggregates() {
    verify(
        r#"fn main(){
 input!{edges:[(usize,usize);2]}
 let v=match edges[1]{(0,x)=>x,(x,y)=>x+y};
 let a=[1,3,2];
 let p=a.iter().copied().product::<i32>();
 let lo=a.iter().copied().min().unwrap();
 let hi=a.iter().copied().max().unwrap_or_default();
 let r=Some(8).ok_or(0).ok().unwrap();
 let e=Err(7).err().unwrap();
 println!("{} {} {} {} {} {}",v,p,lo,hi,r,e);
}"#,
        "1 3 0 9",
        "9 6 1 3 8 7",
    );
}
use rust_engine::{execute_with_input, run_profile, Config};
fn verify(src: &str, input: &str, out: &str) {
    let events = execute_with_input(src, input).unwrap_or_else(|e| panic!("{:?}", e.error));
    let output = events
        .iter()
        .filter_map(|e| {
            if let Action::Output { text } = &e.action {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(output, out);
    assert_eq!(
        run_profile(src, input, Config::default()).unwrap().output,
        format!("{out}\n")
    );
}
#[test]
fn weighted_paths() {
    verify(
        r#"use std::cmp::Reverse;
use std::collections::BinaryHeap;
use proconio::{input, marker::Usize1};
fn main() {
    input! { n: usize, m: usize, edges: [(Usize1,Usize1,usize);m] }
    let mut g = vec![vec![]; n];
    for &(a,b,w) in &edges {
        g[a].push((b,w));
        g[b].push((a,w));
    }
    let mut dist = vec![1000000000; n];
    let mut pq = BinaryHeap::new();
    dist[0] = 0;
    pq.push(Reverse((0,0)));
    while let Some(Reverse((d,u))) = pq.pop() {
        if dist[u] < d { continue; }
        for &(to,cost) in &g[u] {
            if dist[to] > d + cost {
                dist[to] = d + cost;
                pq.push(Reverse((dist[to], to)));
            }
        }
    }
    println!("{:?}", dist);
}"#,
        "5 6\n1 2 6\n1 3 2\n2 3 1\n2 4 3\n3 5 8\n4 5 1\n",
        "[0, 3, 2, 6, 7]",
    );
}
#[test]
fn heap_ties() {
    verify(
        r#"use std::cmp::Reverse; use std::collections::BinaryHeap;
 fn main(){
 let mut pq=BinaryHeap::new();
 pq.push(Reverse((2,4)));pq.push(Reverse((1,9)));pq.push(Reverse((2,3)));
 while let Some(Reverse((x,y)))=pq.pop(){println!("{} {} {}",x,y,pq.len());}
 println!("{}",pq.is_empty());
 }"#,
        "",
        "1 9 2\n2 3 1\n2 4 0\ntrue",
    );
}
