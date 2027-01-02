/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/i18n/strings.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: String literals of a Rust source file, with escapes resolved    */
/*            (normal and raw strings).                                       */
/*                                                                            */
/* ************************************************************************** */

//! String literals of a Rust source file, with escapes resolved (normal and raw strings).

/// (text, line) of every string literal before the first `#[cfg(test)]`.
pub fn literals(src: &str) -> Vec<(String, usize)> {
    let src = src.find("#[cfg(test)]").map_or(src, |i| &src[..i]);
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut out) = (0usize, 1usize, Vec::new());
    while i < c.len() {
        let start = line;
        let next = c.get(i + 1).copied();
        if c[i] == '/' && next == Some('/') {
            i = c[i..].iter().position(|x| *x == '\n').map_or(c.len(), |p| i + p);
        } else if c[i] == '/' && next == Some('*') {
            let end = find(&c, i + 2, &['*', '/']).map_or(c.len(), |e| e + 2);
            line += count_lines(&c[i..end]);
            i = end;
        } else if c[i] == '\'' {
            i = char_end(&c, i);
        } else if c[i] == '"' {
            let (text, end) = normal(&c, i + 1);
            line += count_lines(&c[i..end]);
            out.push((text, start));
            i = end;
        } else if let Some((text, end)) = raw(&c, i) {
            line += count_lines(&c[i..end]);
            out.push((text, start));
            i = end;
        } else {
            line += usize::from(c[i] == '\n');
            i += 1;
        }
    }
    out
}

fn count_lines(c: &[char]) -> usize {
    c.iter().filter(|x| **x == '\n').count()
}

fn find(c: &[char], from: usize, pat: &[char]) -> Option<usize> {
    (from..c.len().saturating_sub(pat.len() - 1)).find(|&k| c[k..k + pat.len()] == *pat)
}

/// Skip a char literal or a lifetime (`'a`).
fn char_end(c: &[char], i: usize) -> usize {
    match (c.get(i + 1), c.get(i + 2), c.get(i + 3)) {
        (Some('\\'), _, _) => c[i + 2..].iter().position(|x| *x == '\'').map_or(c.len(), |p| i + 3 + p),
        (Some(_), Some('\''), _) => i + 3,
        _ => i + 1,
    }
}

/// Body of a `"…"` literal starting after the quote; returns (text, index after the closing quote).
fn normal(c: &[char], mut i: usize) -> (String, usize) {
    let mut s = String::new();
    while i < c.len() && c[i] != '"' {
        if c[i] != '\\' {
            s.push(c[i]);
            i += 1;
            continue;
        }
        let n = c.get(i + 1).copied().unwrap_or(' ');
        i += 2;
        match n {
            'n' => s.push('\n'),
            't' => s.push('\t'),
            'r' => s.push('\r'),
            '0' => s.push('\0'),
            '\n' => {
                while i < c.len() && c[i].is_whitespace() {
                    i += 1;
                }
            }
            'u' => i = unicode(c, i, &mut s),
            x => s.push(x),
        }
    }
    (s, i + 1)
}

fn unicode(c: &[char], i: usize, s: &mut String) -> usize {
    let end = c[i..].iter().position(|x| *x == '}').map_or(c.len(), |p| i + p);
    let hex: String = c[i..end].iter().filter(|x| x.is_ascii_hexdigit()).collect();
    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
        s.push(ch);
    }
    end + 1
}

/// `r"…"` / `r#"…"#` (also `br`), only when `r` starts a token.
fn raw(c: &[char], i: usize) -> Option<(String, usize)> {
    if c[i] != 'r' || (i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_')) {
        return None;
    }
    let hashes = c[i + 1..].iter().take_while(|x| **x == '#').count();
    if c.get(i + 1 + hashes) != Some(&'"') {
        return None;
    }
    let body = i + 2 + hashes;
    let mut close = vec!['"'];
    close.extend(std::iter::repeat_n('#', hashes));
    let end = find(c, body, &close)?;
    Some((c[body..end].iter().collect(), end + close.len()))
}
