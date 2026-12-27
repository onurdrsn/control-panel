/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/tests.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the analysis engine.                             */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the analysis engine.

use super::*;
use crate::model::*;

fn base_report() -> Report {
    let mut r = Report::default();
    r.security.firewalls.push(Firewall {
        name: "firewalld".into(),
        installed: true,
        active: true,
        ..Default::default()
    });
    r.security.access.apparmor_enabled = true;
    r
}

#[test]
fn clean_report_scores_100() {
    let a = analyze(&base_report());
    assert!(a.findings.is_empty(), "{:?}", a.findings);
    assert_eq!(a.score, 100);
    assert_eq!(a.verdicts.len(), 9);
    assert!(a.verdicts.iter().all(|v| v.sev == Sev::Ok));
}

#[test]
fn nopasswd_rule_is_critical() {
    let mut r = base_report();
    r.security.sudoers.push(crate::parse::sudoers::classify(
        "/etc/sudoers.d/x",
        1,
        "bob ALL=(ALL) NOPASSWD: ALL",
    ));
    let a = analyze(&r);
    assert_eq!(a.level, Some(Sev::Crit));
    assert!(a.findings[0].title.contains("bob"));
    assert_eq!(a.findings[0].target, Target::Security(SecTab::Privileges));
    assert_eq!(a.score, 86);
}

#[test]
fn remote_brute_force_detected() {
    let mut r = base_report();
    let fail = |i: i64| AuthFail {
        epoch: 1000 + i * 30,
        rhost: "198.51.100.9".into(),
        service: "sshd".into(),
        user: "root".into(),
        ..Default::default()
    };
    r.activity.auth_failures = (0..8).map(fail).collect();
    r.threats.brute = brute_groups(&r.activity.auth_failures);
    assert_eq!(r.threats.brute[0].peak_10min, 8);
    let a = analyze(&r);
    assert!(a.findings.iter().any(|f| f.title.starts_with("Kaba kuvvet saldırısı")));
    assert_eq!(a.verdicts[0].sev, Sev::Crit);
}

#[test]
fn sliding_window_peak() {
    assert_eq!(brute::peak(&[0, 100, 700, 800, 900], 600), 3);
    assert_eq!(brute::peak(&[], 600), 0);
}

#[test]
fn firewalld_port_decisions() {
    let zone = Zone {
        name: "public".into(),
        default: true,
        fields: vec![("services".into(), "ssh mdns".into()), ("ports".into(), "8000-8010/tcp".into())],
    };
    let fw = Firewall { name: "firewalld".into(), active: true, zones: vec![zone], ..Default::default() };
    let p = |port: u16| Port { proto: "tcp".into(), port, public: true, ..Default::default() };
    assert!(port_allowed(&fw, &p(22)).unwrap().contains("ssh"));
    assert!(port_allowed(&fw, &p(8005)).is_some());
    assert!(port_allowed(&fw, &p(3389)).is_none());
    let rm = |service: &str| FwChange::RemoveService { zone: "public".into(), service: service.into() };
    assert_eq!(close_plan(&fw, &p(22)), vec![rm("ssh")]);
    assert_eq!(close_plan(&fw, &p(8005)), vec![FwChange::Reject { zone: "public".into() }]);
    assert!(close_plan(&fw, &p(3389)).is_empty());
}

#[test]
fn docker_ports_bypass_firewall() {
    let mut r = base_report();
    r.security.ports.push(Port {
        proto: "tcp".into(),
        port: 80,
        process: "docker-proxy".into(),
        public: true,
        ..Default::default()
    });
    let a = analyze(&r);
    assert!(a.exposure[0].allowed);
    assert!(a.findings.iter().any(|f| f.sev == Sev::Warn && f.cat == "Ağ"));
}

#[test]
fn score_diminishes_repeats() {
    let f = |sev| finding(sev, "X", String::new(), String::new(), Target::Overview);
    assert_eq!(score::score(&[f(Sev::Crit), f(Sev::Crit)]), 100 - 14 - 4);
    assert_eq!(score::score(&vec![f(Sev::Crit); 40]), 0);
}
