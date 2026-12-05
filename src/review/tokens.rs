//! Hashes the tokens of Rust source, leaving out comments and doc comments,
//! so that a change to either, or to the layout, keeps the hash
//! ([ADR 6](https://eirik2020.github.io/archbook/adr/0006-hash-code-as-rustfmt-formats-it-without-comments.html)).

use std::fmt::Write as _;
use std::str::FromStr;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use sha2::{Digest, Sha256};

/// The SHA-256, in hex, of the tokens of `text` with doc attributes left out.
pub fn hash(text: &str) -> Result<String, String> {
    let tokens = TokenStream::from_str(text).map_err(|e| e.to_string())?;
    let mut normal = String::new();
    write_tokens(tokens, &mut normal);
    let digest = Sha256::digest(normal.as_bytes());
    Ok(digest
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        }))
}

/// Writes one token per word, doc attributes left out. A punctuation mark
/// records whether it joins the next, so `->` and `- >` stay distinct.
fn write_tokens(tokens: TokenStream, out: &mut String) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut index = 0;
    while index < trees.len() {
        if let Some(length) = doc_attribute(&trees[index..]) {
            index += length;
            continue;
        }
        match &trees[index] {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::None => ("", ""),
                };
                out.push_str(open);
                out.push(' ');
                write_tokens(group.stream(), out);
                out.push_str(close);
            }
            TokenTree::Ident(ident) => {
                let _ = write!(out, "{ident}");
            }
            TokenTree::Punct(punct) => {
                out.push(punct.as_char());
                if punct.spacing() == Spacing::Joint {
                    out.push('~');
                }
            }
            TokenTree::Literal(literal) => {
                let _ = write!(out, "{literal}");
            }
        }
        out.push(' ');
        index += 1;
    }
}

/// How many trees a doc attribute, `# [doc = …]` or `# ! [doc = …]`, spans
/// if one starts at the first tree. The lexer turns doc comments into these,
/// and `#![doc = include_str!("README.md")]` is one too.
fn doc_attribute(trees: &[TokenTree]) -> Option<usize> {
    let TokenTree::Punct(hash) = trees.first()? else {
        return None;
    };
    if hash.as_char() != '#' {
        return None;
    }
    let inner = matches!(trees.get(1), Some(TokenTree::Punct(bang)) if bang.as_char() == '!');
    let at = if inner { 2 } else { 1 };
    let TokenTree::Group(group) = trees.get(at)? else {
        return None;
    };
    let is_doc = group.delimiter() == Delimiter::Bracket
        && matches!(group.stream().into_iter().next(), Some(TokenTree::Ident(ident)) if ident == "doc");
    is_doc.then_some(at + 1)
}

#[cfg(test)]
mod tests {
    use super::hash;

    #[test]
    fn layout_and_comments_do_not_change_the_hash() {
        let original = "/// Adds.\nfn add(a: u8) -> u8 { a + 1 }\n";
        let reformatted = "//! A module.\n#![doc = include_str!(\"README.md\")]\n\n// Why.\nfn add( a : u8 )\n    -> u8 {\n    /* inline */ a + 1\n}\n";
        assert_eq!(hash(original).unwrap(), hash(reformatted).unwrap());
    }

    #[test]
    fn a_token_change_does_change_it() {
        let base = hash("fn f() -> u8 { 1 }").unwrap();
        assert_ne!(base, hash("fn f() -> u8 { 2 }").unwrap());
        assert_ne!(base, hash("fn g() -> u8 { 1 }").unwrap());
        assert_ne!(
            hash("fn f() { a - > b }").unwrap(),
            hash("fn f() { a -> b }").unwrap()
        );
        assert_ne!(
            hash("#[inline] fn f() {}").unwrap(),
            hash("fn f() {}").unwrap(),
            "only doc attributes are left out"
        );
    }

    #[test]
    fn text_that_is_not_rust_is_an_error() {
        assert!(hash("fn f() { \"unterminated }").is_err());
    }
}
