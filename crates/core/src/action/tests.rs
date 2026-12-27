/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/tests.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for action validation and helper argument encoding.  */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for action validation and helper argument encoding.

use super::*;

#[test]
fn unit_names_accept_real_world_values() {
    for n in ["sshd.service", "getty@tty1.service", "dbus-:1.2-org.x.service", "Spooler", "com.apple.ftpd"] {
        assert!(valid_unit_name(n), "{n}");
    }
}

#[test]
fn unit_names_reject_injection() {
    for n in ["", "-h", "--now", ".hidden", "a b", "x;rm", "../etc", "a/b", "$(id)", "a\nb"] {
        assert!(!valid_unit_name(n), "{n:?}");
    }
    assert!(!valid_unit_name(&"a".repeat(256)));
}

#[test]
fn container_refs() {
    assert!(valid_container_ref("4f2a9c1d"));
    assert!(valid_container_ref("ghcr.io/org/app:1.2@sha256:abc"));
    assert!(!valid_container_ref("-f"));
    assert!(!valid_container_ref("a b"));
    assert!(!valid_container_ref("../x"));
}

#[test]
fn helper_args_roundtrip() {
    let a = helper_args(UnitOp::Restart, "nginx.service").unwrap();
    assert_eq!(a, ["unit", "restart", "nginx.service"]);
    assert_eq!(parse_helper_args(&a).unwrap(), (UnitOp::Restart, "nginx.service".to_string()));
}

#[test]
fn helper_args_reject_bad_input() {
    assert!(helper_args(UnitOp::Stop, "--all").is_none());
    let bad = |v: &[&str]| parse_helper_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(bad(&["unit", "kill", "a.service"]).is_err());
    assert!(bad(&["unit", "stop", "-x"]).is_err());
    assert!(bad(&["unit", "stop"]).is_err());
}

#[test]
fn op_keywords_parse_back() {
    for op in UnitOp::ALL {
        assert_eq!(UnitOp::parse(op.keyword()), Some(op));
    }
    assert!(UnitOp::Stop.is_disruptive());
    assert!(!UnitOp::Start.is_disruptive());
}
