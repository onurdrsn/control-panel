/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/tests.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for the edit module: sudoers, drop-in conf files,         */
/*            crontabs, units, autostart and keys.                            */
/*                                                                            */
/* ************************************************************************** */

//! Tests for the edit module: sudoers, drop-in conf files, crontabs, units, autostart and keys.

use super::conf::{Style, get, set};
use super::cron::{save, valid_schedule, validate_table};
use super::files::*;
use super::sudoers::*;
use crate::model::CronEntry;

const SUDO: &str = "Defaults env_reset\nalice ALL=(ALL) \\\n  NOPASSWD: ALL\n%wheel ALL=(ALL) ALL\n";

#[test]
fn sudo_rule_spans_follow_continuations() {
    assert_eq!(rule_span(SUDO, 2), Some((1, 2)));
    assert_eq!(rule_span(SUDO, 4), Some((3, 3)));
    assert_eq!(rule_span(SUDO, 9), None);
    assert_eq!(rule_span(SUDO, 0), None);
}

#[test]
fn sudo_rules_are_replaced_and_removed() {
    let r = replace_rule(SUDO, 2, "alice ALL=(ALL) ALL").unwrap();
    assert_eq!(r, "Defaults env_reset\nalice ALL=(ALL) ALL\n%wheel ALL=(ALL) ALL\n");
    let d = remove_rule(SUDO, 2).unwrap();
    assert_eq!(d, "Defaults env_reset\n%wheel ALL=(ALL) ALL\n");
    let a = append_rule("", "bob ALL=(ALL) ALL");
    assert!(a.starts_with('#') && a.ends_with("bob ALL=(ALL) ALL\n"));
}

#[test]
fn sudo_drafts_roundtrip_and_validate() {
    let d = SudoDraft::parse("alice ALL=(root) NOPASSWD: /usr/bin/zypper, /usr/bin/systemctl").unwrap();
    assert!(d.nopasswd && d.runas == "root" && d.who == "alice");
    assert_eq!(d.line(), "alice ALL=(root) NOPASSWD: /usr/bin/zypper, /usr/bin/systemctl");
    assert!(d.problems().is_empty());
    let bad = SudoDraft { who: "a b".into(), commands: "rm -rf".into(), ..Default::default() };
    assert_eq!(bad.problems().len(), 2);
    assert!(SudoDraft::parse("%wheel ALL=(ALL:ALL) ALL").is_some());
    assert!(SudoDraft::parse("Cmnd_Alias X = /bin/a").is_none() || SudoDraft::parse("x").is_none());
}

#[test]
fn conf_set_replaces_once_and_appends() {
    let t = "# keep\nPasswordAuthentication yes\npasswordauthentication yes\nX11Forwarding no\n";
    let r = set(t, Style::Sshd, "PasswordAuthentication", "no");
    assert_eq!(r, "# keep\nPasswordAuthentication no\nX11Forwarding no\n");
    let n = set("", Style::Sysctl, "net.ipv4.tcp_syncookies", "1");
    assert!(n.starts_with("# Managed") && n.ends_with("net.ipv4.tcp_syncookies = 1\n"));
    assert_eq!(get(&n, Style::Sysctl, "net.ipv4.tcp_syncookies").as_deref(), Some("1"));
    assert_eq!(get(t, Style::Sshd, "x11forwarding").as_deref(), Some("no"));
}

fn job(s: &str, u: &str, c: &str) -> CronEntry {
    CronEntry { source: String::new(), user: u.into(), schedule: s.into(), command: c.into() }
}

#[test]
fn cron_schedules() {
    for s in ["* * * * *", "*/5 0-6 1,15 jan mon-fri", "@reboot", "@daily"] {
        assert!(valid_schedule(s), "{s}");
    }
    for s in ["* * * *", "@sometimes", "* * * * * *", "1 2 3 4 $(x)"] {
        assert!(!valid_schedule(s), "{s}");
    }
}

#[test]
fn cron_lines_change_in_place() {
    let t = "MAILTO=\"\"\n0 3 * * * /usr/bin/backup\n@reboot /usr/bin/x\n";
    let old = job("0 3 * * *", "me", "/usr/bin/backup");
    let new = job("30 4 * * *", "me", "/usr/bin/backup --full");
    let r = save(t, Some(&old), Some(&new), false).unwrap();
    assert_eq!(r, "MAILTO=\"\"\n30 4 * * * /usr/bin/backup --full\n@reboot /usr/bin/x\n");
    let d = save(&r, Some(&new), None, false).unwrap();
    assert_eq!(d, "MAILTO=\"\"\n@reboot /usr/bin/x\n");
    let a = save("", None, Some(&job("@daily", "root", "/bin/true")), true).unwrap();
    assert_eq!(a, "@daily root /bin/true\n");
    assert!(save(t, Some(&job("1 1 1 1 1", "", "nope")), None, false).is_err());
}

#[test]
fn system_tables_are_validated() {
    assert!(validate_table("SHELL=/bin/sh\n# c\n0 1 * * * root /bin/true\n").is_ok());
    assert!(validate_table("0 1 * * *\n").is_err());
    assert!(validate_table("0 1 * * * -bad /bin/true\n").is_err());
}

#[test]
fn unit_drafts() {
    let d =
        UnitDraft { description: "Yedek".into(), exec_start: "/usr/bin/yedek".into(), ..Default::default() };
    let t = d.render(false);
    assert!(t.contains("ExecStart=/usr/bin/yedek") && t.contains("WantedBy=multi-user.target"));
    assert!(d.render(true).contains("WantedBy=default.target"));
    assert!(d.problems("yedek.service").is_empty());
    assert_eq!(d.problems("../x").len(), 1);
    let bad = UnitDraft { exec_start: "yedek".into(), user: "-r".into(), ..Default::default() };
    assert_eq!(bad.problems("a.service").len(), 2);
}

#[test]
fn autostart_and_slug() {
    let e = autostart_entry("Not Defteri", "/usr/bin/gedit", "", false);
    assert!(e.contains("Name=Not Defteri") && e.contains("Hidden=true") && !e.contains("Comment"));
    assert_eq!(slug("  My App 2! "), "my-app-2");
    assert_eq!(slug("çç"), "uygulama");
}

#[test]
fn authorized_keys_editing() {
    let k1 = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAbc alice@pc";
    let k2 = "from=\"10.0.0.1\" ssh-rsa AAAAB3NzaC1yc2EAAAADAQAB bob";
    let t = format!("# keys\n{k1}\n{k2}\n");
    assert_eq!(key_parts(k2).unwrap().0, "ssh-rsa");
    let r = edit_keys(&t, None, Some("AAAAC3NzaC1lZDI1NTE5AAAAIAbc"));
    assert_eq!(r, format!("# keys\n{k2}\n"));
    assert_eq!(edit_keys(&r, Some(k2), None), r);
    assert!(edit_keys("", Some(k1), None).ends_with("alice@pc\n"));
    assert!(key_parts("not a key").is_none());
}

#[test]
fn visudo_baseline_problems_do_not_block() {
    let perm = "/usr/etc/sudoers: bad permissions, should be mode 0440";
    let before = format!("{perm}\n/etc/sudoers.d/90-x: parsed OK\n");
    assert!(new_problems(&before, perm).is_empty());
    let after = format!("{perm}\n/etc/sudoers.d/50-a:3:7: syntax error\n");
    assert_eq!(new_problems(&before, &after), vec!["/etc/sudoers.d/50-a:3:7: syntax error".to_string()]);
}
