/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/aide.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: AIDE details: per-file report entries, database paths from      */
/*            `aide.conf`, and ignore rules.                                  */
/*                                                                            */
/* ************************************************************************** */

//! AIDE details: per-file report entries, database paths from `aide.conf`, and ignore rules.

use crate::model::IntegrityEntry;

/// Entries of an AIDE `--check` report with their "Detailed information" lines (at most `max`).
pub fn entries(text: &str, max: usize) -> Vec<IntegrityEntry> {
    let mut out: Vec<IntegrityEntry> = Vec::new();
    let mut kind = "";
    let mut detail_of: Option<usize> = None;
    for line in text.lines() {
        let t = line.trim();
        match t {
            "Added entries:" => kind = "added",
            "Removed entries:" => kind = "removed",
            "Changed entries:" => kind = "changed",
            "Detailed information about changes:" => kind = "detail",
            _ => {}
        }
        if kind == "detail" {
            detail_of = detail_line(t, &out, detail_of);
            if let (Some(i), false) = (detail_of, is_head(t))
                && !t.is_empty()
                && out[i].detail.len() < 12
            {
                out[i].detail.push(t.split_whitespace().collect::<Vec<_>>().join(" "));
            }
            continue;
        }
        if let (true, Some(path)) = (!kind.is_empty() && out.len() < max, entry_path(t)) {
            out.push(IntegrityEntry { kind: kind.into(), path: path.into(), detail: Vec::new() });
        }
    }
    out
}

fn is_head(t: &str) -> bool {
    ["File: ", "Directory: ", "Link: "].iter().any(|h| t.starts_with(h))
}

/// Track which entry the following detail lines belong to.
fn detail_line(t: &str, out: &[IntegrityEntry], cur: Option<usize>) -> Option<usize> {
    if !is_head(t) {
        return if t.starts_with("---") { None } else { cur };
    }
    let path = t.split_once(": ").map(|(_, p)| p.trim()).unwrap_or("");
    out.iter().position(|e| e.path == path)
}

/// `f+++++++: /path`, `d   ...  .C.. : /path` → `/path`.
fn entry_path(t: &str) -> Option<&str> {
    let (flags, path) = t.split_once(": ")?;
    let path = path.trim();
    let flags_ok = !flags.is_empty() && !flags.contains("entries") && flags.len() < 40;
    (flags_ok && path.starts_with('/')).then_some(path)
}

/// (database_in, database_out) file paths from `aide.conf`, with `@@define` variables expanded.
pub fn databases(conf: &str) -> (String, String) {
    let mut vars: Vec<(String, String)> = Vec::new();
    let (mut db_in, mut db_out) =
        (String::from("/var/lib/aide/aide.db"), String::from("/var/lib/aide/aide.db.new"));
    for l in conf.lines().map(str::trim) {
        if let Some(rest) = l.strip_prefix("@@define ") {
            if let Some((k, v)) = rest.split_once(char::is_whitespace) {
                vars.push((k.trim().into(), v.trim().into()));
            }
            continue;
        }
        let Some((k, v)) = l.split_once('=') else { continue };
        let mut v = v.trim().trim_start_matches("file:").to_string();
        for (name, val) in &vars {
            v = v.replace(&format!("@@{{{name}}}"), val);
        }
        match k.trim() {
            "database_in" | "database" => db_in = v,
            "database_out" => db_out = v,
            _ => {}
        }
    }
    (db_in, db_out)
}

/// Top-level trees that may be ignored as a whole; anything else needs at least two components,
/// so a click can never switch off integrity checking for /etc, /usr or /boot.
const IGNORABLE_TOP: &[&str] =
    &["/dev", "/proc", "/sys", "/run", "/tmp", "/var/tmp", "/var/cache", "/var/log", "/home"];

/// AIDE negative rule (`!<regex>`) for a path and everything below it; `None` when refused.
pub fn ignore_rule(path: &str) -> Option<String> {
    let p = path.trim_end_matches('/');
    let parts = p.split('/').filter(|c| !c.is_empty()).count();
    let clean = p.starts_with('/') && !p.chars().any(|c| c.is_whitespace() || c.is_control());
    let safe = !p.split('/').any(|c| c == ".." || c == ".");
    if !clean || !safe || (parts < 2 && !IGNORABLE_TOP.contains(&p)) || (parts == 2 && p == "/var/lib") {
        return None;
    }
    let mut rule = String::from("!");
    for c in p.chars() {
        if ".*+?()[]{}|^$\\".contains(c) {
            rule.push('\\');
        }
        rule.push(c);
    }
    Some(rule)
}

pub const IGNORE_MARK: &str = "# Security Manager: yoksayılan yollar";

/// Add `rule` under the Security Manager block; `None` when it is already there.
pub fn add_ignore(conf: &str, rule: &str) -> Option<String> {
    if conf.lines().any(|l| l.trim() == rule) {
        return None;
    }
    let mut out = conf.trim_end().to_string();
    if !conf.contains(IGNORE_MARK) {
        out.push_str(&format!("\n\n{IGNORE_MARK}"));
    }
    out.push_str(&format!("\n{rule}\n"));
    Some(out)
}
