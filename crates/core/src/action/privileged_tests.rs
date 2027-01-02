/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/privileged_tests.rs                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Round-trip and rejection tests for privileged helper requests.  */
/*                                                                            */
/* ************************************************************************** */

//! Round-trip and rejection tests for privileged helper requests.

use super::*;
use crate::action::install::PkgManager;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn every_request_roundtrips() {
    let all = [
        Priv::Unit { op: UnitOp::DisableNow, name: "sshd.service".into() },
        Priv::Sysctl { key: "net.ipv4.tcp_syncookies".into(), value: "1".into() },
        Priv::Sshd { key: "passwordauthentication".into(), value: "no".into() },
        Priv::LogDenied { value: "all".into() },
        Priv::Lockdown { mode: "integrity".into() },
        Priv::Port { close: true, port: 22, proto: Proto::Tcp },
        Priv::Kill { pid: 4242, comm: "Web Content".into() },
        Priv::Install { tool: "fail2ban".into(), manager: PkgManager::Zypper },
        Priv::FileWrite { kind: FileKind::Sudoers, name: "50-control-panel".into() },
        Priv::FileDelete { kind: FileKind::UnitDropin, name: "nginx.service".into() },
        Priv::UserAdd { name: "deniz".into(), admin: true },
        Priv::User { op: UserOp::Lock, name: "misafir".into() },
        Priv::AppArmor { profile: "/usr/bin/man".into(), enforce: false },
        Priv::PromiscOff { iface: "enp3s0".into() },
        Priv::Firewall { on: true },
        Priv::Lockout { threshold: 10 },
        Priv::SshKeyAdd { user: "alice".into() },
        Priv::SshKeyDel { user: "alice".into(), key: "AAAAC3NzaC1lZDI1NTE5AAAAIAbc".into() },
    ];
    for p in all {
        assert_eq!(Priv::parse(&p.args()).as_ref(), Ok(&p), "{:?}", p.args());
    }
}

#[test]
fn values_outside_the_allow_lists_are_refused() {
    for bad in [
        &["unit", "stop", "--all"][..],
        &["sysctl", "kernel.modprobe", "/tmp/x"],
        &["sysctl", "net.ipv4.tcp_syncookies", "7"],
        &["sshd", "authorizedkeyscommand", "/bin/sh"],
        &["port", "close", "0/tcp"],
        &["port", "close", "22/icmp"],
        &["kill", "1", "systemd"],
        &["lockout", "1"],
        &["lockout", "-5"],
        &["install", "../../bin/sh"],
        &["file", "write", "sudoers", "../shadow"],
        &["file", "write", "sudoers", "a.b"],
        &["file", "write", "unit", "x.conf"],
        &["user", "delete", "root"],
        &["user", "add", "-o", "admin"],
        &["apparmor", "enforce", "-x"],
        &["promisc-off", "eth0;id"],
        &["sshkey", "del", "alice", "not base64!"],
        &["reboot"],
    ] {
        assert!(Priv::parse(&args(bad)).is_err(), "{bad:?}");
    }
}

#[test]
fn input_requirements() {
    assert!(Priv::FileWrite { kind: FileKind::CronD, name: "x".into() }.needs_input());
    assert!(Priv::User { op: UserOp::Password, name: "a".into() }.needs_input());
    assert!(!Priv::User { op: UserOp::Lock, name: "a".into() }.needs_input());
    assert!(UserOp::Delete.refused_on_self() && !UserOp::Password.refused_on_self());
    assert!(Priv::parse(&args(&["user", "password", "root"])).is_ok());
}

#[test]
fn install_names_its_package_manager() {
    let p = Priv::Install { tool: "fail2ban".into(), manager: PkgManager::Zypper };
    assert_eq!(p.args(), args(&["install", "fail2ban", "zypper"]));
    assert!(Priv::parse(&args(&["install", "fail2ban"])).is_err());
    assert!(Priv::parse(&args(&["install", "fail2ban", "nope"])).is_err());
    // ufw has no winget package: refused before anything runs.
    assert!(Priv::parse(&args(&["install", "ufw", "winget"])).is_err());
}

#[test]
fn aide_requests_round_trip_and_refuse_wide_paths() {
    for p in [Priv::AideIgnore { path: "/dev".into() }, Priv::AideRebase] {
        assert_eq!(Priv::parse(&p.args()), Ok(p.clone()));
    }
    let wide = Priv::AideIgnore { path: "/etc".into() }.args();
    assert!(Priv::parse(&wide).is_err());
}
