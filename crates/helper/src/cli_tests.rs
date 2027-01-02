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
use cp_core::action::{Priv, UnitOp};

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
    let want = Priv::Unit { op: UnitOp::Restart, name: "sshd.service".into() };
    assert_eq!(r.command, Command::Admin(want));
    assert!(parse(&v(&["unit", "mask", "sshd.service"])).is_err());
    assert!(parse(&v(&["unit", "stop", "--force"])).is_err());
    assert!(parse(&v(&["unit", "stop", "a;rm -rf /"])).is_err());
}

#[cfg(all(target_os = "linux", not(feature = "store")))]
#[test]
fn update_takes_a_package_and_nothing_else() {
    let r = parse(&v(&["update", "--package", "/tmp/a.deb", "--input", "/tmp/control-panel-in-1"])).unwrap();
    assert_eq!((r.command, r.package), (Command::Update, Some("/tmp/a.deb".into())));
    assert!(parse(&v(&["update", "now"])).is_err());
}

#[cfg(feature = "store")]
#[test]
fn the_store_edition_has_no_update_command() {
    assert!(parse(&v(&["update", "--package", "/tmp/a.deb"])).is_err());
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

#[test]
fn admin_requests_carry_input_and_caller() {
    let r = parse(&v(&[
        "file",
        "write",
        "sudoers",
        "50-x",
        "--input",
        "/tmp/control-panel-in-1",
        "--caller",
        "ali",
    ]))
    .unwrap();
    assert_eq!(r.input.as_deref(), Some(Path::new("/tmp/control-panel-in-1")));
    assert_eq!(r.caller, "ali");
    assert!(parse(&v(&["sysctl", "kernel.modprobe", "/tmp/x"])).is_err());
    assert!(parse(&v(&["collect", "--input"])).is_err());
}

#[test]
fn input_files_are_checked() {
    let dir = std::env::temp_dir();
    let good = dir.join(format!("control-panel-in-test-{}", std::process::id()));
    std::fs::write(&good, "x").unwrap();
    assert_eq!(read_input(&good).as_deref(), Ok("x"));
    std::fs::remove_file(&good).unwrap();
    let bad = dir.join(format!("other-{}", std::process::id()));
    std::fs::write(&bad, "x").unwrap();
    assert!(read_input(&bad).is_err());
    std::fs::remove_file(&bad).unwrap();
    assert!(read_input(Path::new("/etc/passwd")).is_err());
}
