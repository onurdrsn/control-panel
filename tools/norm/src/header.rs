/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/header.rs                                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: 42-style file headers: rendering, validation and automatic      */
/*            insertion (`--fix`).                                            */
/*                                                                            */
/* ************************************************************************** */

//! 42-style file headers: rendering, validation and automatic insertion (`--fix`).

pub const AUTHOR: &str = "onurdrsn <github.com/onurdrsn>";
pub const PROJECT: &str = "control-panel";
pub const CREATED: &str = "2026/12/27";
const WIDTH: usize = 80;

/// Comment syntax of a file kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// `/* … */` boxes (Rust).
    Block,
    /// `#` boxes (TOML, shell, Make, CMake, YAML, PowerShell, desktop).
    Hash,
    /// `<!-- … -->` (XML, SVG).
    Xml,
}

fn frame(style: Style) -> (&'static str, &'static str, char) {
    match style {
        Style::Block => ("/*", "*/", '*'),
        Style::Hash => ("#", "#", '*'),
        Style::Xml => ("<!--", "-->", '='),
    }
}

/// Split text into chunks of at most `n` characters on word boundaries.
pub fn wrap(text: &str, n: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for w in text.split_whitespace() {
        let cur = lines.last_mut().unwrap_or_else(|| unreachable!());
        if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > n {
            lines.push(w.to_string());
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    }
    lines
}

/// Render the full header for `path` with the given purpose.
pub fn render(style: Style, path: &str, purpose: &str) -> String {
    let (l, r, fill) = frame(style);
    let inner = WIDTH - l.chars().count() - r.chars().count();
    let rule = format!("{l} {} {r}", fill.to_string().repeat(inner - 2));
    let row = |t: &str| format!("{l}   {t:<w$} {r}", w = inner - 4);
    let mut out = vec![rule.clone(), row("")];
    out.push(row(&format!("File:    {path}")));
    out.push(row(&format!("By:      {AUTHOR}")));
    out.push(row(&format!("Created: {CREATED}")));
    out.push(row(&format!("Project: {PROJECT}")));
    for (i, p) in wrap(purpose, inner - 13).iter().enumerate() {
        out.push(row(&format!("{}{p}", if i == 0 { "Purpose: " } else { "         " })));
    }
    out.push(row(""));
    out.push(rule);
    out.join("\n") + "\n"
}

/// Whether the first lines carry a valid header (author, file name and purpose).
pub fn has_header(text: &str) -> bool {
    let top: Vec<&str> = text.lines().take(16).collect();
    let has = |k: &str| top.iter().any(|l| l.contains(k));
    has(&format!("By:      {AUTHOR}")) && has("File:") && has("Purpose:")
}

/// Purpose from the first `//!` doc line, a leading `# Purpose:` line or an `<!-- Purpose: -->` line.
pub fn purpose_of(text: &str) -> Option<String> {
    let doc = text
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("//!").map(str::trim).filter(|s| !s.is_empty()));
    let hash = || {
        text.lines()
            .take_while(|l| l.starts_with('#'))
            .find_map(|l| l.split_once("Purpose:").map(|(_, p)| p.trim().trim_end_matches('#').trim()))
    };
    let xml = || {
        text.lines().take(3).find_map(|l| {
            let inner = l.trim().strip_prefix("<!--")?.strip_suffix("-->")?;
            inner.split_once("Purpose:").map(|(_, p)| p.trim())
        })
    };
    doc.or_else(hash).or_else(xml).map(String::from)
}

fn is_xml_purpose(l: &str) -> bool {
    l.trim_start().starts_with("<!-- Purpose:")
}

/// Insert a header (replacing a leading `#` comment block for Hash files).
pub fn fix(style: Style, path: &str, text: &str, purpose: &str) -> String {
    let head = render(style, path, purpose);
    match style {
        Style::Block => format!("{head}\n{text}"),
        Style::Hash => {
            let (shebang, rest) = match text.strip_prefix("#!") {
                Some(_) => {
                    text.split_once('\n').map(|(a, b)| (format!("{a}\n"), b)).unwrap_or((String::new(), text))
                }
                None => (String::new(), text),
            };
            let body: String = rest.lines().skip_while(|l| l.starts_with('#')).collect::<Vec<_>>().join("\n");
            format!(
                "{shebang}{head}{}\n",
                if body.starts_with('\n') { body } else { format!("\n{body}") }.trim_end()
            )
        }
        Style::Xml => {
            let kept: String =
                text.lines().filter(|l| !is_xml_purpose(l)).map(|l| format!("{l}\n")).collect();
            match kept.split_once("?>\n") {
                Some((decl, rest)) if kept.starts_with("<?xml") => format!("{decl}?>\n{head}{rest}"),
                _ => format!("{head}{kept}"),
            }
        }
    }
}

#[cfg(test)]
#[path = "header_tests.rs"]
mod tests;
