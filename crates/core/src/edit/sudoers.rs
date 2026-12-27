/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/sudoers.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: sudoers editing: locate a (continued) rule by its first line,   */
/*            replace/remove it, build rules from a form.                     */
/*                                                                            */
/* ************************************************************************** */

//! sudoers editing: locate a (continued) rule by its first line, replace/remove it, build rules from a form.

/// Rule built by the "sudo rule" form: `who host=(runas) [NOPASSWD:] commands`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SudoDraft {
    pub who: String,
    pub host: String,
    pub runas: String,
    pub nopasswd: bool,
    pub commands: String,
}

impl SudoDraft {
    /// The sudoers line for this draft.
    pub fn line(&self) -> String {
        let tag = if self.nopasswd { "NOPASSWD: " } else { "" };
        let host = if self.host.trim().is_empty() { "ALL" } else { self.host.trim() };
        let runas = if self.runas.trim().is_empty() { "ALL" } else { self.runas.trim() };
        format!("{} {host}=({runas}) {tag}{}", self.who.trim(), self.commands.trim())
    }

    /// Problems that would make the rule invalid or dangerous to save.
    pub fn problems(&self) -> Vec<&'static str> {
        let mut p = Vec::new();
        let who = self.who.trim();
        let name = who.strip_prefix('%').unwrap_or(who);
        if name.is_empty() || !(name == "ALL" || crate::action::valid_account_name(name)) {
            p.push("Kim: kullanıcı adı, %grup ya da ALL olmalı");
        }
        let cmds: Vec<&str> = self.commands.split(',').map(str::trim).collect();
        if cmds.iter().any(|c| c.is_empty() || !(*c == "ALL" || c.starts_with('/'))) {
            p.push("Komutlar: ALL ya da tam yolla (/usr/bin/…) virgülle ayrılmış olmalı");
        }
        let word = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || "_-.%:,".contains(c));
        if !word(self.host.trim()) || !word(self.runas.trim()) {
            p.push("Ana makine / farklı kullanıcı yalnızca ad içerebilir");
        }
        if self.line().contains('\n') {
            p.push("Kural tek satır olmalı");
        }
        p
    }

    /// Best-effort reverse of [`SudoDraft::line`]; `None` for anything more complex.
    pub fn parse(text: &str) -> Option<SudoDraft> {
        let (who, rest) = text.trim().split_once(char::is_whitespace)?;
        let (host, rest) = rest.trim().split_once('=')?;
        let rest = rest.trim();
        let (runas, rest) = match rest.strip_prefix('(') {
            Some(r) => r.split_once(')').map(|(a, b)| (a.trim(), b.trim()))?,
            None => ("", rest),
        };
        let (nopasswd, commands) = match rest.strip_prefix("NOPASSWD:") {
            Some(c) => (true, c.trim()),
            None => (false, rest.strip_prefix("PASSWD:").unwrap_or(rest).trim()),
        };
        if commands.contains(':') {
            return None;
        }
        Some(SudoDraft {
            who: who.into(),
            host: host.trim().into(),
            runas: runas.into(),
            nopasswd,
            commands: commands.into(),
        })
    }
}

/// 0-based inclusive line range of the logical line starting at 1-based `line`.
pub fn rule_span(content: &str, line: usize) -> Option<(usize, usize)> {
    let lines: Vec<&str> = content.lines().collect();
    let start = line.checked_sub(1).filter(|i| *i < lines.len())?;
    let mut end = start;
    while lines[end].ends_with('\\') && end + 1 < lines.len() {
        end += 1;
    }
    Some((start, end))
}

fn splice(content: &str, line: usize, with: Option<&str>) -> Option<String> {
    let (a, b) = rule_span(content, line)?;
    let mut lines: Vec<&str> = content.lines().collect();
    match with {
        Some(t) => {
            lines.splice(a..=b, [t]);
        }
        None => {
            lines.drain(a..=b);
        }
    }
    Some(lines.join("\n") + "\n")
}

/// Replace the rule starting at `line` with `text`.
pub fn replace_rule(content: &str, line: usize, text: &str) -> Option<String> {
    splice(content, line, Some(text))
}

/// Remove the rule starting at `line` (with its continuation lines).
pub fn remove_rule(content: &str, line: usize) -> Option<String> {
    splice(content, line, None)
}

/// Append a rule, starting a fresh file with an explanatory header.
pub fn append_rule(content: &str, text: &str) -> String {
    let base = if content.trim().is_empty() {
        "# Managed with Security Manager (control-panel). Validated with visudo before saving.\n".to_string()
    } else {
        format!("{}\n", content.trim_end())
    };
    format!("{base}{text}\n")
}

/// Problems `visudo -c` reports in `after` that were not already in `before`.
///
/// Distributions can ship warnings the user did not cause (openSUSE installs `/usr/etc/sudoers`
/// with mode 0444, which `visudo -c` always reports). Only a problem a change introduced may
/// block it; "parsed OK" lines and blank lines are not problems.
pub fn new_problems(before: &str, after: &str) -> Vec<String> {
    let problems = |t: &str| -> Vec<String> {
        t.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.ends_with("parsed OK"))
            .map(|l| l.trim_start_matches("visudo:").trim().to_string())
            .collect()
    };
    let old = problems(before);
    problems(after).into_iter().filter(|p| !old.contains(p)).collect()
}
