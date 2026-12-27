/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/conf.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `key = value` (sysctl.d) and `Keyword value` (sshd_config.d)    */
/*            drop-in files: set one key, keep the rest.                      */
/*                                                                            */
/* ************************************************************************** */

//! `key = value` (sysctl.d) and `Keyword value` (sshd_config.d) drop-in files: set one key, keep the rest.

/// Syntax of a drop-in file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// `net.ipv4.tcp_syncookies = 1`
    Sysctl,
    /// `PasswordAuthentication no` (keys are case-insensitive)
    Sshd,
}

const HEADER: &str = "# Managed with Security Manager (control-panel). Changes here are made from the app.\n";

fn key_of(style: Style, line: &str) -> Option<String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
        return None;
    }
    let k = match style {
        Style::Sysctl => t.split('=').next()?.trim().to_string(),
        Style::Sshd => t.split_whitespace().next()?.to_lowercase(),
    };
    Some(k)
}

/// Set `key` to `value`: the first active line for the key is replaced and duplicates are dropped;
/// the key is appended when absent.
pub fn set(content: &str, style: Style, key: &str, value: &str) -> String {
    let want = if style == Style::Sshd { key.to_lowercase() } else { key.to_string() };
    let line = match style {
        Style::Sysctl => format!("{key} = {value}"),
        Style::Sshd => format!("{key} {value}"),
    };
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for l in content.lines() {
        if key_of(style, l).as_deref() == Some(want.as_str()) {
            if !done {
                out.push(line.clone());
                done = true;
            }
        } else {
            out.push(l.to_string());
        }
    }
    if !done {
        out.push(line);
    }
    let body = out.join("\n");
    if body.starts_with('#') { format!("{body}\n") } else { format!("{HEADER}{body}\n") }
}

/// Value currently written for `key`, if any.
pub fn get(content: &str, style: Style, key: &str) -> Option<String> {
    let want = if style == Style::Sshd { key.to_lowercase() } else { key.to_string() };
    content.lines().find(|l| key_of(style, l).as_deref() == Some(want.as_str())).map(|l| match style {
        Style::Sysctl => l.split_once('=').map(|(_, v)| v.trim().to_string()).unwrap_or_default(),
        Style::Sshd => l.split_whitespace().nth(1).unwrap_or("").to_string(),
    })
}
