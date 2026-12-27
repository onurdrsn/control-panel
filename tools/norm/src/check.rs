/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/check.rs                                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Norm rules applied to one file.                                 */
/*                                                                            */
/* ************************************************************************** */

//! Norm rules applied to one file.

use crate::header::{self, Style};
use crate::lexer;

pub const MAX_FN_LINES: usize = 50;
pub const MAX_FILE_LINES: usize = 300;
pub const MAX_LINE_WIDTH: usize = 120;

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub line: usize,
    pub rule: &'static str,
    pub message: String,
}

fn v(line: usize, rule: &'static str, message: String) -> Violation {
    Violation { line, rule, message }
}

/// Check `text` of a file of the given style. Rust files get every rule.
pub fn check(style: Style, text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    if !header::has_header(text) {
        out.push(v(1, "header", "missing 42-style header (run `make norm-fix`)".into()));
    }
    if style != Style::Block {
        return out;
    }
    let n = text.lines().count();
    if n > MAX_FILE_LINES {
        out.push(v(n, "file-length", format!("{n} lines (max {MAX_FILE_LINES})")));
    }
    for (i, l) in text.lines().enumerate() {
        let w = l.chars().count();
        if w > MAX_LINE_WIDTH {
            out.push(v(i + 1, "line-width", format!("{w} columns (max {MAX_LINE_WIDTH})")));
        }
    }
    for f in lexer::functions(text) {
        if f.body_lines > MAX_FN_LINES {
            out.push(v(
                f.line,
                "fn-length",
                format!("fn {} has {} lines (max {MAX_FN_LINES})", f.name, f.body_lines),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_header(body: &str) -> String {
        header::render(Style::Block, "x.rs", "test") + body
    }

    #[test]
    fn clean_file_passes() {
        assert!(check(Style::Block, &with_header("fn a() {\n    1;\n}\n")).is_empty());
    }

    #[test]
    fn reports_every_rule() {
        let long_fn = format!("fn big() {{\n{}}}\n", "    x();\n".repeat(MAX_FN_LINES + 1));
        let wide = format!("// {}\n", "a".repeat(MAX_LINE_WIDTH));
        let filler = "\n".repeat(MAX_FILE_LINES);
        let rules: Vec<&str> =
            check(Style::Block, &format!("{long_fn}{wide}{filler}")).iter().map(|v| v.rule).collect();
        assert_eq!(rules, ["header", "file-length", "line-width", "fn-length"]);
    }

    #[test]
    fn non_rust_files_only_need_a_header() {
        let t = header::render(Style::Hash, "Makefile", "build") + &"x\n".repeat(900);
        assert!(check(Style::Hash, &t).is_empty());
    }
}
