/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/review_tests.rs                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crates/core/src/analysis/review_tests.rs for the Control Panel  */
/*            project                                                         */
/*                                                                            */
/* ************************************************************************** */

use super::*;
use crate::model::*;

fn report_with(changes: Vec<Change>) -> Report {
    let mut r = Report::default();
    r.security.firewalls.push(Firewall {
        name: "firewalld".into(),
        installed: true,
        active: true,
        ..Default::default()
    });
    r.security.access.apparmor_enabled = true;
    let count = changes.len();
    r.activity.changes.insert("ssh".into(), KeyChanges { count, items: changes });
    r
}

fn change(epoch: i64, exe: &str) -> Change {
    Change { epoch, exe: exe.into(), comm: "x".into(), auid: "alcatraz".into(), ..Default::default() }
}

#[test]
fn changes_made_through_the_helper_are_not_critical() {
    let r = report_with(vec![change(10, TRUSTED_EXE[0])]);
    let a = analyze(&r);
    assert_eq!(a.findings.len(), 1);
    assert_eq!(a.findings[0].sev, Sev::Info);
    assert_eq!(a.crit_changes, 0);
    // A copy of the helper elsewhere is not trusted.
    let a = analyze(&report_with(vec![change(10, "/tmp/control-panel-helper")]));
    assert_eq!((a.findings[0].sev, a.crit_changes), (Sev::Crit, 1));
}

#[test]
fn acknowledged_changes_come_back_only_with_new_events() {
    let mut review = Review::default();
    review.ack("change:ssh", 20);
    let a = analyze_with(&report_with(vec![change(10, "/usr/bin/vim")]), &review);
    assert!(a.findings.is_empty() && a.reviewed.is_empty());
    assert_eq!((a.score, a.crit_changes), (100, 0));
    let a = analyze_with(&report_with(vec![change(10, "/usr/bin/vim"), change(30, "/usr/bin/vim")]), &review);
    assert_eq!((a.findings[0].sev, a.crit_changes), (Sev::Crit, 1));
    assert!(a.findings[0].detail.starts_with("1 olay"));
}

#[test]
fn acknowledged_findings_are_listed_but_not_scored() {
    let mut r = report_with(Vec::new());
    r.security.sudoers.push(crate::parse::sudoers::classify(
        "/etc/sudoers.d/x",
        1,
        "bob ALL=(ALL) NOPASSWD: ALL",
    ));
    let key = analyze(&r).findings[0].key.clone();
    let mut review = Review::default();
    review.ack(&key, 1);
    let a = analyze_with(&r, &review);
    assert_eq!((a.score, a.level, a.reviewed.len()), (100, None, 1));
    review.unack(&key);
    assert_eq!(analyze_with(&r, &review).score, 86);
}
