// Standalone Rust input! subset for the offline WASI compiler. This file is
// prepended to the user's code only after checking the original source.
#[allow(dead_code)]
fn __av_word<T: std::str::FromStr>() -> T {
    std::thread_local! {
        static TOKENS: std::cell::RefCell<(String,usize)> = {
            let mut s=String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(),&mut s).unwrap();
            std::cell::RefCell::new((s,0))
        };
    }
    TOKENS.with(|input| {
        let mut state = input.borrow_mut();
        let rest = state.0[state.1..].trim_start();
        let word = rest
            .split_whitespace()
            .next()
            .expect("input! は入力が不足しています");
        let x = word.parse().ok().expect("input! の型を確認してください");
        state.1 = state.0.len() - rest.len() + word.len();
        x
    })
}
macro_rules! __av_read {
    (Usize1) => { crate::__av_word::<usize>().checked_sub(1).expect("Usize1") };
    (Isize1) => { crate::__av_word::<isize>() - 1 };
    (Chars) => { crate::__av_word::<String>().chars().collect::<Vec<_>>() };
    (Bytes) => { crate::__av_word::<String>().into_bytes() };
    (proconio::marker::$marker:ident) => { __av_read!($marker) };
    ([$t:tt; $n:expr]) => {{let n:usize=$n; (0..n).map(|_|__av_read!($t)).collect::<Vec<_>>()}};
    ([$t:tt]) => { __av_read!([$t; crate::__av_word::<usize>()]) };
    (($($t:tt),+ $(,)?)) => { ($(__av_read!($t),)+) };
    ($ty:ty) => { crate::__av_word::<$ty>() };
}
macro_rules! __av_input {
    () => {};
    (,) => {};
    (mut $name:ident : $t:tt $(, $($tail:tt)*)?) => {
        let mut $name=__av_read!($t);
        __av_input!($($($tail)*)?);
    };
    ($name:ident : $t:tt $(, $($tail:tt)*)?) => {
        let $name=__av_read!($t);
        __av_input!($($($tail)*)?);
    };
    ($name:ident : proconio::marker::$t:ident $(, $($tail:tt)*)?) => {
        let $name=__av_read!($t);
        __av_input!($($($tail)*)?);
    };
    ($($other:tt)*) => { compile_error!("照合ではこの input! 形式に対応していません"); };
}
#[allow(unused_imports, dead_code)]
mod proconio {
    pub(crate) use __av_input as input;
    pub mod marker {
        pub struct Usize1;
        pub struct Isize1;
        pub struct Chars;
        pub struct Bytes;
    }
}
#[allow(unused_imports)]
use proconio::*;
