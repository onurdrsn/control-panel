/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/authlog_tests.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for authentication log parsing.                      */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for authentication log parsing.

use super::*;

#[test]
fn sshd_invalid_user() {
    let (u, h, _) = failure_fields("sshd", "Invalid user admin from 198.51.100.7 port 4242");
    assert_eq!((u.as_str(), h.as_str()), ("admin", "198.51.100.7"));
}

#[test]
fn sshd_failed_password() {
    let (u, h, _) = failure_fields("sshd", "Failed password for root from 192.0.2.1 port 22 ssh2");
    assert_eq!((u.as_str(), h.as_str()), ("root", "192.0.2.1"));
}

#[test]
fn pam_message() {
    let m = "pam_unix(gdm-password:auth): authentication failure; logname= uid=0 euid=0 tty=/dev/tty7 ruser= \
        rhost=  user=alice";
    let (u, h, t) = failure_fields("gdm-password", m);
    assert_eq!((u.as_str(), h.as_str(), t.as_str()), ("alice", "", "/dev/tty7"));
}

#[test]
fn sudo_journal_entry() {
    let c =
        sudo_command("alice : TTY=pts/0 ; PWD=/home/alice ; USER=root ; COMMAND=/usr/bin/zypper up").unwrap();
    assert_eq!((c.user.as_str(), c.tty.as_str(), c.run_as.as_str()), ("alice", "pts/0", "root"));
    assert_eq!(c.command, "/usr/bin/zypper up");
    assert!(!c.denied);
}

#[test]
fn sudo_denied_entry() {
    let m = "alice : a password is required ; TTY=pts/1 ; PWD=/ ; USER=root ; COMMAND=/usr/bin/true";
    let c = sudo_command(m).unwrap();
    assert!(c.denied);
    assert_eq!(c.reason, "a password is required");
    assert!(sudo_command("pam_unix(sudo:session): session opened").is_none());
}

#[test]
fn remote_detection() {
    assert!(is_remote("203.0.113.1"));
    assert!(!is_remote("127.0.0.1"));
    assert!(!is_remote("/dev/tty7"));
    assert!(!is_remote(""));
}
