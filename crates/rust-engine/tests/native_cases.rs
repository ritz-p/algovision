use algovision_trace::Action;
use rust_engine::{execute_with_input, run_profile};
#[test]
fn compare_native_with_real_inputs() {
    macro_rules! verify {
        ($ty:ty,$name:ident,$expr:expr,$values:expr) => {
            for $name in $values {
                let src=concat!("fn main(){input!{",stringify!($name),":",stringify!($ty),"}println!(\"{}\",",stringify!($expr),");}");
                let input=format!("{}\n",$name);
                let expected=format!("{}",$expr);
                let events=execute_with_input(src,&input).unwrap();
                assert!(events.iter().any(|e|matches!(&e.action,Action::Output{text} if text==&expected)),"{src} {input}");
                assert_eq!(run_profile(src,&input,Default::default()).unwrap().output,expected+"\n");
            }
        }
    }
    verify!(u8, x, x.saturating_add(10), [0u8, 1, 245, 246, 254, 255]);
    verify!(i16, x, x.count_ones(), [-32768i16, -257, -1, 0, 1, 32767]);
    verify!(
        usize,
        x,
        x.checked_pow(2).unwrap_or(17),
        [0usize, 1, 2, 31, 1000, 99999]
    );
    verify!(i64, x, x.div_euclid(7), [-11i64, -7, -1, 0, 1, 22]);
    verify!(
        String,
        x,
        x.replace("ab", "x"),
        ["ab", "aba", "abab", "hi", "あab", "aabb"]
    );
}
