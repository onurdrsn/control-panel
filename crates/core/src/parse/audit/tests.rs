/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/audit/tests.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for audit record parsing and event assembly.         */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for audit record parsing and event assembly.

use super::*;

const EXEC: &str = concat!(
    r#"type=SYSCALL msg=audit(1700000000.100:7): arch=c000003e syscall=59 success=yes exit=0 tty=pts0 "#,
    r#"auid=1000 uid=0 comm="ls" exe="/usr/bin/ls" key="komut""#,
    "\n",
    r#"type=EXECVE msg=audit(1700000000.100:7): argc=2 a0="ls" a1=2D6C61
type=CWD msg=audit(1700000000.100:7): cwd="/home/u"
type=PATH msg=audit(1700000000.100:7): item=0 name="/usr/bin/ls" nametype=NORMAL"#
);

fn names(v: &str) -> String {
    match v {
        "1000" => "alice".into(),
        "0" => "root".into(),
        x => x.into(),
    }
}

#[test]
fn record_header_is_parsed() {
    let r = record("type=CWD msg=audit(1700000000.100:7): cwd=\"/\"").unwrap();
    assert_eq!((r.kind, r.id, r.epoch, r.body), ("CWD", "1700000000.100:7", 1700000000, "cwd=\"/\""));
    assert!(record("garbage").is_none());
}

#[test]
fn unhex_decodes_and_unquotes() {
    assert_eq!(unhex("2D6C61"), "-la");
    assert_eq!(unhex("\"quoted\""), "quoted");
    assert_eq!(unhex("6100620063"), "a b c");
    assert_eq!(unhex("1000"), "\u{10} ", "numeric fields must be read raw");
    assert_eq!(unhex("xyz"), "xyz");
}

#[test]
fn terminal_command_is_assembled() {
    let mut a = Assembler::new(0, names);
    EXEC.lines().for_each(|l| a.line(l));
    let out = a.finish();
    assert_eq!(out.terminal.len(), 1);
    let t = &out.terminal[0];
    assert_eq!((t.auid.as_str(), t.uid.as_str(), t.tty.as_str()), ("alice", "root", "pts0"));
    assert_eq!(t.command, "ls -la");
    assert_eq!(t.cwd, "/home/u");
}

#[test]
fn old_records_are_skipped() {
    let mut a = Assembler::new(1800000000, names);
    EXEC.lines().for_each(|l| a.line(l));
    assert!(a.finish().terminal.is_empty());
}

#[test]
fn change_and_denial_and_auth() {
    let mut a = Assembler::new(0, names);
    a.line(concat!(
        r#"type=SYSCALL msg=audit(1700000001.1:9): syscall=257 tty=(none) auid=1000 uid=0 "#,
        r#"comm="vi" exe="/usr/bin/vi" key="hesap""#
    ));
    a.line(r#"type=PATH msg=audit(1700000001.1:9): item=0 name="/etc/passwd" nametype=NORMAL"#);
    a.line(r#"type=AVC msg=audit(1700000002.1:10): apparmor="DENIED" operation="open" profile="p" name="/x" comm="c""#);
    a.line(r#"type=AVC msg=audit(1700000003.1:11): apparmor="DENIED" operation="open" profile="p" name="/x" comm="c""#);
    a.line(concat!(
        r#"type=USER_AUTH msg=audit(1700000004.1:12): pid=1 uid=0 msg='op=PAM:authentication acct="bob" "#,
        r#"exe="/usr/sbin/sshd" addr=203.0.113.9 terminal=ssh res=failed'"#
    ));
    let out = a.finish();
    assert_eq!(out.changes["hesap"].count, 1);
    assert_eq!(out.changes["hesap"].items[0].paths, ["/etc/passwd"]);
    assert_eq!((out.denials_total, out.denials.len(), out.denials[0].count), (2, 1, 2));
    assert_eq!(out.auth[0].user, "bob");
    assert_eq!(out.auth[0].rhost, "203.0.113.9");
    assert_eq!(out.auth[0].service, "audit:sshd");
}

#[test]
fn file_events_get_full_paths_and_meaning() {
    use super::files::{full_paths, syscall};
    let it = |n: &str, t: &str| (n.to_string(), t.to_string());
    let items = vec![it("/etc/cron.d/", "PARENT"), it("tabs", "CREATE"), it("(null)", "NORMAL")];
    assert_eq!(full_paths(&items, "/"), vec!["/etc/cron.d/tabs (+)"]);
    assert_eq!(full_paths(&[it("crontab;6b329bed", "CREATE")], "/etc"), vec!["/etc/crontab (+)"]);
    assert_eq!(full_paths(&[it("/etc/sudoers.d/", "PARENT")], "/"), vec!["/etc/sudoers.d/"]);
    assert_eq!(syscall("c000003e", "258"), Some(("mkdirat", "klasör oluşturma")));
    assert_eq!(syscall("c00000b7", "35"), Some(("unlinkat", "silme")));
    assert_eq!(syscall("c000003e", "9999"), None);
}
