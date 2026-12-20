//! Reading and adding `mod` lines.

use anyhow::{Result, anyhow};
use proc_macro2::{TokenStream, TokenTree};

/// The modules a file declares at its top level.
pub struct Modules {
    names: Vec<String>,
    /// Where the last `mod name;` ends. An inline `mod name { .. }` is not a place to add to.
    last: Option<usize>,
}

impl Modules {
    pub fn read(text: &str) -> Result<Self> {
        let tokens: TokenStream = text
            .parse()
            .map_err(|error| anyhow!("not valid Rust: {error}"))?;
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        let mut modules = Self {
            names: Vec::new(),
            last: None,
        };
        for window in tokens.windows(3) {
            let [TokenTree::Ident(word), TokenTree::Ident(name), end] = window else {
                continue;
            };
            if word != "mod" {
                continue;
            }
            modules.names.push(name.to_string());
            if let TokenTree::Punct(semicolon) = end {
                modules.last = Some(semicolon.span().byte_range().end);
            }
        }
        Ok(modules)
    }

    pub fn has(&self, name: &str) -> bool {
        self.names.iter().any(|have| have == name)
    }

    /// `text` with `lines` added under its last `mod` line, or `None` if it has none. The top of a
    /// file is no place for them: it may hold `//!` or `#![..]`, which have to come first.
    pub fn insert(&self, text: &str, lines: &[String]) -> Option<String> {
        let last = self.last?;
        let at = text[last..].find('\n').map_or(text.len(), |n| last + n + 1);
        let (before, after) = text.split_at(at);
        Some(join(before, lines) + after)
    }
}

/// `text`, then `lines`, with the line endings `text` uses.
pub fn join(text: &str, lines: &[String]) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out += newline;
    }
    for line in lines {
        out += line;
        out += newline;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn insert(text: &str) -> Option<String> {
        let modules = Modules::read(text).unwrap();
        modules.insert(text, &["mod ui;".to_owned()])
    }

    #[test]
    fn goes_under_the_last_mod_line() {
        let text = "//! Café.\n#![forbid(unsafe_code)]\n\nmod app; // the app\npub mod view;\n\nfn main() {}\n\nmod tests {\n    mod inner;\n}\n";
        let want = text.replace("pub mod view;\n", "pub mod view;\nmod ui;\n");
        assert_eq!(insert(text).unwrap(), want);
    }

    #[test]
    fn keeps_windows_line_endings() {
        assert_eq!(
            insert("mod view;\r\nfn main() {}\r\n").unwrap(),
            "mod view;\r\nmod ui;\r\nfn main() {}\r\n"
        );
    }

    #[test]
    fn gives_up_without_a_mod_line() {
        assert!(insert("// mod view;\nfn main() {}\n").is_none());
    }
}
