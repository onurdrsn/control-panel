/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/lexer.rs                                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Minimal Rust lexer: blanks out comments and literals, then      */
/*            locates function bodies.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Minimal Rust lexer: blanks out comments and literals, then locates function bodies.

/// Source with comments, strings and char literals replaced by spaces (newlines kept),
/// so braces and keywords can be found without false positives.
pub fn code_mask(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        let end = if c[i] == '/' && next == Some('/') {
            skip_line(&c, i)
        } else if c[i] == '/' && next == Some('*') {
            skip_block(&c, i)
        } else if c[i] == '"' {
            skip_string(&c, i)
        } else if let Some(e) = raw_string(&c, i) {
            e
        } else if c[i] == '\'' {
            char_literal(&c, i).unwrap_or(i + 1)
        } else {
            out.push(c[i]);
            i += 1;
            continue;
        };
        let lit = c[i] == '\'' && end == i + 1;
        for ch in &c[i..end] {
            out.push(if *ch == '\n' {
                '\n'
            } else if lit {
                *ch
            } else {
                ' '
            });
        }
        i = end;
    }
    out
}

fn skip_line(c: &[char], i: usize) -> usize {
    c[i..].iter().position(|x| *x == '\n').map(|p| i + p).unwrap_or(c.len())
}

fn skip_block(c: &[char], mut i: usize) -> usize {
    let mut depth = 0;
    while i < c.len() {
        if c[i] == '/' && c.get(i + 1) == Some(&'*') {
            depth += 1;
            i += 2;
        } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    c.len()
}

fn skip_string(c: &[char], mut i: usize) -> usize {
    i += 1;
    while i < c.len() {
        match c[i] {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    c.len()
}

/// `r"…"`, `r#"…"#`, `br"…"` — returns the index after the literal.
fn raw_string(c: &[char], i: usize) -> Option<usize> {
    let prev_ident = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
    let mut j = i;
    if c[j] == 'b' {
        j += 1;
    }
    if prev_ident || c.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let hashes = c[j..].iter().take_while(|x| **x == '#').count();
    j += hashes;
    if c.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < c.len() {
        if c[j] == '"' && c[j + 1..].iter().take(hashes).filter(|x| **x == '#').count() == hashes {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(c.len())
}

/// `'x'`, `'\n'`, `'\u{1F600}'` — None for lifetimes such as `'a`.
fn char_literal(c: &[char], i: usize) -> Option<usize> {
    if c.get(i + 1) == Some(&'\\') {
        let close = c[i + 2..].iter().position(|x| *x == '\'')?;
        return Some(i + 2 + close + 1);
    }
    (c.get(i + 2) == Some(&'\'')).then_some(i + 3)
}

/// A function found in the source.
#[derive(Debug, PartialEq, Eq)]
pub struct Func {
    pub name: String,
    /// 1-based line of the `fn` keyword.
    pub line: usize,
    /// Lines strictly between the opening and the closing brace.
    pub body_lines: usize,
}

/// Every function with a body (trait method declarations without a body are skipped).
pub fn functions(src: &str) -> Vec<Func> {
    let m: Vec<char> = code_mask(src).chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 2 < m.len() {
        if is_fn_keyword(&m, i)
            && let Some(f) = function_at(&m, i)
        {
            out.push(f);
        }
        i += 1;
    }
    out
}

fn is_fn_keyword(m: &[char], i: usize) -> bool {
    let before_ok = i == 0 || !(m[i - 1].is_alphanumeric() || m[i - 1] == '_');
    before_ok && m[i] == 'f' && m[i + 1] == 'n' && m[i + 2].is_whitespace()
}

fn line_of(m: &[char], i: usize) -> usize {
    m[..i].iter().filter(|c| **c == '\n').count() + 1
}

fn function_at(m: &[char], at: usize) -> Option<Func> {
    let name: String = m[at + 3..]
        .iter()
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| c.is_alphanumeric() || **c == '_')
        .collect();
    if name.is_empty() {
        return None;
    }
    let (mut paren, mut j) = (0i32, at + 2);
    let open = loop {
        match m.get(j)? {
            '(' | '[' => paren += 1,
            ')' | ']' => paren -= 1,
            ';' if paren == 0 => return None,
            '{' if paren == 0 => break j,
            _ => {}
        }
        j += 1;
    };
    let mut depth = 0;
    for (k, ch) in m.iter().enumerate().skip(open) {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let (l0, l1) = (line_of(m, open), line_of(m, k));
                    return Some(Func { name, line: line_of(m, at), body_lines: l1.saturating_sub(l0 + 1) });
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
#[path = "lexer_tests.rs"]
mod tests;
