/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/helper/src/cli_tests.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the helper's argument validation.                */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the helper's argument validation.

use super::*;

fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn collect_with_since() {
    let r = parse(&v(&["collect", "--since", "2026-12-27 00:00:00"])).unwrap();
    assert_eq!(r.command, Command::Collect { since: "2026-12-27 00:00:00".into() });
    assert_eq!(r.out, None);
}

#[test]
fn unit_commands_are_validated() {
    let r = parse(&v(&["unit", "restart", "sshd.service"])).unwrap();
    assert_eq!(r.command, Command::Unit { op: UnitOp::Restart, name: "sshd.service".into() });
    assert!(parse(&v(&["unit", "mask", "sshd.service"])).is_err());
    assert!(parse(&v(&["unit", "stop", "--force"])).is_err());
    assert!(parse(&v(&["unit", "stop", "a;rm -rf /"])).is_err());
}

#[test]
fn rejects_unknown_and_extra_args() {
    assert!(parse(&v(&["shell"])).is_err());
    assert!(parse(&v(&["collect", "extra"])).is_err());
    assert!(parse(&v(&[])).is_err());
}

#[test]
fn out_path_must_be_fresh_temp_file() {
    let ok = std::env::temp_dir().join(format!("control-panel-test-{}.json", std::process::id()));
    assert!(parse(&v(&["collect", "--out", &ok.to_string_lossy()])).is_ok());
    assert!(parse(&v(&["collect", "--out", "/etc/passwd"])).is_err());
    let wrong_name = std::env::temp_dir().join("evil.json");
    assert!(parse(&v(&["collect", "--out", &wrong_name.to_string_lossy()])).is_err());
}
