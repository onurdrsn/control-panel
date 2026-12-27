/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/cron.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crontab parsing for system tables (with a user column) and      */
/*            per-user tables.                                                */
/*                                                                            */
/* ************************************************************************** */

//! crontab parsing for system tables (with a user column) and per-user tables.

use crate::model::CronEntry;

/// Parse a crontab. `user_field` is true for /etc/crontab and /etc/cron.d files.
pub fn parse(source: &str, text: &str, user_field: bool, owner: &str) -> Vec<CronEntry> {
    text.lines().filter_map(|l| entry(source, l.trim(), user_field, owner)).collect()
}

fn entry(source: &str, t: &str, user_field: bool, owner: &str) -> Option<CronEntry> {
    if t.is_empty() || t.starts_with('#') || is_assignment(t) {
        return None;
    }
    let parts: Vec<&str> = t.split_whitespace().collect();
    let n = if t.starts_with('@') { 1 } else { 5 };
    let cmd_at = if user_field { n + 1 } else { n };
    if parts.len() <= cmd_at {
        return None;
    }
    Some(CronEntry {
        source: source.into(),
        user: if user_field { parts[n].into() } else { owner.into() },
        schedule: parts[..n].join(" "),
        command: parts[cmd_at..].join(" "),
    })
}

/// `SHELL=/bin/sh`, `MAILTO=""` … (variable lines, not jobs).
pub fn is_assignment(t: &str) -> bool {
    if t.starts_with('@') || t.starts_with(|c: char| c.is_ascii_digit() || c == '*') {
        return false;
    }
    t.split_once('=').map(|(k, _)| !k.trim().is_empty() && !k.trim().contains(' ')).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_table_with_user_column() {
        let t = "SHELL=/bin/sh\nMAILTO=\"\"\n# x\n17 * * * * root cd / && run-parts --report \
            /etc/cron.hourly\n@reboot root /usr/bin/x\n";
        let v = parse("/etc/crontab", t, true, "");
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].user.as_str(), v[0].schedule.as_str()), ("root", "17 * * * *"));
        assert!(v[0].command.starts_with("cd /"));
        assert_eq!(v[1].schedule, "@reboot");
    }

    #[test]
    fn user_table_without_user_column() {
        let v = parse("crontab -l", "*/5 * * * * /home/a/backup.sh --fast\n", false, "alice");
        assert_eq!(v[0].user, "alice");
        assert_eq!(v[0].command, "/home/a/backup.sh --fast");
    }

    #[test]
    fn short_lines_are_ignored() {
        assert!(parse("x", "* * * *\n", false, "a").is_empty());
        assert!(is_assignment("PATH=/usr/bin"));
        assert!(!is_assignment("0 1 * * * a=b cmd"));
    }
}
