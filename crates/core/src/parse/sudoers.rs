/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/sudoers.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: sudoers parsing: continuation joining, include discovery and    */
/*            per-rule risk rating.                                           */
/*                                                                            */
/* ************************************************************************** */

//! sudoers parsing: continuation joining, include discovery and per-rule risk rating.

use crate::model::{Risk, RuleKind, SudoRule};

/// An `@include` / `@includedir` directive found while parsing.
#[derive(Debug, PartialEq, Eq)]
pub struct Include {
    pub path: String,
    pub dir: bool,
}

/// Parse one sudoers file. Relative include paths are resolved against `dir_of_file`.
pub fn parse(file: &str, dir_of_file: &str, text: &str) -> (Vec<SudoRule>, Vec<Include>) {
    let mut rules = Vec::new();
    let mut includes = Vec::new();
    for (line, t) in logical_lines(text) {
        let t = t.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(inc) = include(t, dir_of_file) {
            includes.push(inc);
            rules.push(SudoRule {
                file: file.into(),
                line,
                kind: RuleKind::Include,
                text: t.into(),
                ..Default::default()
            });
            continue;
        }
        if !t.starts_with('#') {
            rules.push(classify(file, line, t));
        }
    }
    (rules, includes)
}

/// Join backslash-continued lines; yields (first line number, joined text).
pub fn logical_lines(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut start = 0;
    for (i, l) in text.lines().enumerate() {
        if buf.is_empty() {
            start = i + 1;
        }
        match l.strip_suffix('\\') {
            Some(s) => {
                buf.push_str(s);
                buf.push(' ');
            }
            None => {
                buf.push_str(l);
                out.push((start, std::mem::take(&mut buf)));
            }
        }
    }
    if !buf.is_empty() {
        out.push((start, buf));
    }
    out
}

fn include(t: &str, dir: &str) -> Option<Include> {
    let d = t.strip_prefix('#').or_else(|| t.strip_prefix('@'))?;
    let (is_dir, rest) = if let Some(r) = d.strip_prefix("includedir") {
        (true, r)
    } else {
        (false, d.strip_prefix("include")?)
    };
    let target = rest.split_whitespace().next()?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let path = if target.starts_with('/') {
        target.to_string()
    } else {
        format!("{}/{target}", dir.trim_end_matches('/'))
    };
    Some(Include { path, dir: is_dir })
}

/// Rate a non-comment line.
pub fn classify(file: &str, line: usize, t: &str) -> SudoRule {
    let first = t.split_whitespace().next().unwrap_or("");
    let mut r =
        SudoRule { file: file.into(), line, text: t.into(), principal: first.into(), ..Default::default() };
    if first.starts_with("Defaults") {
        r.kind = RuleKind::Defaults;
        (r.risk, r.note) = rate_defaults(&t.to_lowercase());
    } else if ["User_Alias", "Runas_Alias", "Host_Alias", "Cmnd_Alias", "Cmd_Alias"].contains(&first) {
        r.kind = RuleKind::Alias;
    } else {
        r.kind = RuleKind::Rule;
        r.nopasswd = t.contains("NOPASSWD");
        r.all_cmds = grants_all(t);
        (r.risk, r.note) = rate_rule(r.nopasswd, r.all_cmds, first);
    }
    r
}

fn grants_all(t: &str) -> bool {
    let cmds =
        if t.contains(':') { t.rsplit(':').next().unwrap_or("") } else { t.rsplit(')').next().unwrap_or(t) };
    cmds.split(',').any(|c| c.trim() == "ALL") || t.trim_end().ends_with(" ALL")
}

fn rate_defaults(lt: &str) -> (Risk, String) {
    if lt.contains("!authenticate") {
        (Risk::Critical, "Kimlik doğrulama tamamen kapatılmış".into())
    } else if lt.contains("targetpw") || lt.contains("rootpw") {
        (Risk::Normal, "sudo, hedef kullanıcının (root) şifresini ister".into())
    } else if lt.contains("timestamp_timeout") {
        (Risk::Normal, "Şifre hatırlama süresi".into())
    } else if lt.contains("!env_reset") || (lt.contains("env_keep") && lt.contains("ld_")) {
        (Risk::Warning, "Tehlikeli ortam değişkenleri korunuyor".into())
    } else {
        (Risk::Normal, String::new())
    }
}

fn rate_rule(nopasswd: bool, all: bool, who: &str) -> (Risk, String) {
    match (nopasswd, all) {
        (true, true) => (Risk::Critical, "Şifre SORMADAN her komutu root olarak çalıştırabilir".into()),
        (true, false) => (Risk::Warning, "Belirli komutlar şifresiz".into()),
        (false, true) if who == "ALL" => {
            (Risk::Normal, "Herkes sudo kullanabilir — 'Defaults targetpw' varsa root şifresi gerekir".into())
        }
        (false, true) => (Risk::Normal, "Şifreyle her komutu root olarak çalıştırabilir (yönetici)".into()),
        _ => (Risk::Normal, "Sınırlı yetki".into()),
    }
}

/// Whether a file name inside an `includedir` is read by sudo (no dots, no `~`).
pub fn includedir_accepts(name: &str) -> bool {
    !name.ends_with('~') && !name.contains('.')
}

#[cfg(test)]
#[path = "sudoers_tests.rs"]
mod tests;
