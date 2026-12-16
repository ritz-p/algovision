use super::*;
use proc_macro2::{TokenStream, TokenTree};

// Keep host-side compiler input to a single file. This is a preflight check,
// not a sandbox for the compiler. Comparison must be explicitly requested.
pub fn check_comparison(source: &str) -> Result<()> {
    comparison_uses_proconio(source).map(|_| ())
}

/// Validate the entire source and detect the bundled dependency in the same pass.
pub fn comparison_uses_proconio(source: &str) -> Result<bool> {
    if source.len() > MAX_SOURCE {
        return Err(err(Span::call_site(), "ソースは32 KiB以内です"));
    }
    let stream = source
        .parse::<TokenStream>()
        .map_err(|_| err(Span::call_site(), "構文を確認してください"))?;
    check_depth(stream.clone(), 0)?;
    check_tokens(stream)
}
fn check_tokens(stream: TokenStream) -> Result<bool> {
    let mut tokens = stream.into_iter().peekable();
    let mut proconio = false;
    while let Some(token) = tokens.next() {
        let unsupported = match &token {
            TokenTree::Group(g) => {
                proconio |= check_tokens(g.stream())?;
                false
            }
            TokenTree::Ident(id)
                if id == "proconio"
                    || (id == "input"
                        && matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '!')) =>
            {
                proconio = true;
                false
            }
            TokenTree::Ident(id) => matches!(
                id.to_string().trim_start_matches("r#"),
                "include"
                    | "include_str"
                    | "include_bytes"
                    | "env"
                    | "option_env"
                    | "extern"
                    | "unsafe"
                    | "mod"
                    | "macro_rules"
                    | "macro"
                    | "asm"
                    | "global_asm"
                    | "concat_idents"
            ),
            TokenTree::Punct(p) => p.as_char() == '#',
            TokenTree::Literal(_) => false,
        };
        if unsupported {
            return Err(err(
                token.span(),
                "rustc 照合では外部読込・属性・unsafe などは使えません",
            ));
        }
    }
    Ok(proconio)
}
#[test]
fn detects_input_tokens_across_trivia() {
    for source in [
        "fn main(){input ! {n:usize}}",
        "fn main(){input /* comment */ ! (n:usize);}",
        "fn main(){input // next line\n ! [n:usize];}",
        "use proconio::{input,marker::Chars};fn main(){}",
    ] {
        assert!(comparison_uses_proconio(source).unwrap());
    }
    assert!(!comparison_uses_proconio(r#"fn main(){let input="input!"; /* proconio */}"#).unwrap());
    assert!(comparison_uses_proconio("fn main(){input ! {n:usize} {unsafe{}}}").is_err());
}
#[test]
fn rejects_external_inputs() {
    for src in [
        "use std::include_str as a;",
        "mod file;",
        "fn main(){println!(\"{}\",r#env!(\"X\"));}",
        "#[path=\"other\"] mod a;",
        "macro_rules! f{}",
    ] {
        assert!(check_comparison(src).is_err());
    }
    assert!(check_comparison("fn main(){println!(\"include_str!\");}").is_ok());
}
