use super::*;
use proc_macro2::{TokenStream, TokenTree};

// Keep host-side compiler input to a single file. This is a preflight check,
// not a sandbox for the compiler. Comparison must be explicitly requested.
pub fn check_comparison(source: &str) -> Result<()> {
    if source.len() > MAX_SOURCE {
        return Err(err(Span::call_site(), "ソースは32 KiB以内です"));
    }
    let stream = source
        .parse::<TokenStream>()
        .map_err(|_| err(Span::call_site(), "構文を確認してください"))?;
    check_depth(stream.clone(), 0)?;
    check_tokens(stream)
}
fn check_tokens(stream: TokenStream) -> Result<()> {
    for token in stream {
        let unsupported = match &token {
            TokenTree::Group(g) => {
                check_tokens(g.stream())?;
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
                    | "proconio"
                    | "concat_idents"
            ),
            TokenTree::Punct(p) => p.as_char() == '#',
            TokenTree::Literal(_) => false,
        };
        if unsupported {
            return Err(err(token.span(),"rustc 比較は標準ライブラリのみの単一ファイルに対応します。外部読込・属性・unsafe・proconio などは使えません"));
        }
    }
    Ok(())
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
