/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/sudoers_tests.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the sudoers parser.                              */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the sudoers parser.

use super::*;

const SAMPLE: &str = "# comment\nDefaults targetpw\nroot ALL=(ALL) ALL\nalice ALL=(ALL) NOPASSWD: ALL\n\
bob ALL=(root) NOPASSWD: /usr/bin/systemctl restart nginx\nCmnd_Alias NET = /usr/bin/ip, \\\n  /usr/bin/ss\n\
@includedir /etc/sudoers.d\n#include local.conf\n";

#[test]
fn rules_are_rated() {
    let (rules, _) = parse("/etc/sudoers", "/etc", SAMPLE);
    let by = |p: &str| rules.iter().find(|r| r.principal == p).unwrap();
    assert_eq!(by("alice").risk, Risk::Critical);
    assert!(by("alice").nopasswd && by("alice").all_cmds);
    assert_eq!(by("bob").risk, Risk::Warning);
    assert_eq!(by("root").risk, Risk::Normal);
    assert_eq!(by("Defaults").kind, RuleKind::Defaults);
    assert_eq!(by("Cmnd_Alias").kind, RuleKind::Alias);
}

#[test]
fn continuation_lines_are_joined() {
    let (rules, _) = parse("/etc/sudoers", "/etc", SAMPLE);
    let alias = rules.iter().find(|r| r.kind == RuleKind::Alias).unwrap();
    assert!(alias.text.contains("/usr/bin/ss"));
    assert_eq!(alias.line, 6);
}

#[test]
fn includes_are_resolved() {
    let (_, inc) = parse("/etc/sudoers", "/etc", SAMPLE);
    assert_eq!(inc[0], Include { path: "/etc/sudoers.d".into(), dir: true });
    assert_eq!(inc[1], Include { path: "/etc/local.conf".into(), dir: false });
}

#[test]
fn disabled_authentication_is_critical() {
    let r = classify("f", 1, "Defaults !authenticate");
    assert_eq!(r.risk, Risk::Critical);
}

#[test]
fn includedir_name_filter() {
    assert!(includedir_accepts("90-claude"));
    assert!(!includedir_accepts("README.txt"));
    assert!(!includedir_accepts("rule~"));
}
