/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/visible_tests.rs                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for hiding what a platform does not have.                 */
/*                                                                            */
/* ************************************************************************** */

//! Tests for hiding what a platform does not have.

use super::*;
use crate::analysis::{Sev, analyze};
use crate::model::{Service, Setting, Status};

fn report(p: Platform) -> Report {
    let mut r = Report::default();
    r.meta.platform = p;
    r
}

fn with_sshd(installed: bool) -> Report {
    let mut r = report(Platform::Windows);
    r.security.services = vec![Service { unit: "sshd".into(), installed, ..Default::default() }];
    r
}

#[test]
fn windows_hides_unix_sections() {
    let r = report(Platform::Windows);
    for t in [SecTab::Privileges, SecTab::Access, SecTab::Kernel, SecTab::Ssh] {
        assert!(!tab_visible(&r, t), "{t:?}");
        assert!(tab_visible(&report(Platform::Linux), t), "{t:?}");
    }
    let mut r = r;
    r.security.lockout = Some(Default::default());
    let a = analyze(&r);
    assert!(a.layers.iter().any(|l| l.topic == Topic::Lockout && l.sev == Sev::Warn));
    assert!(!topic_visible(&report(Platform::Linux), Topic::Lockout));
    let unix =
        [Topic::AccessControl, Topic::Audit, Topic::Integrity, Topic::Sudo, Topic::Syn, Topic::Fail2ban];
    assert!(a.layers.iter().all(|l| !unix.contains(&l.topic)));
    assert!(a.layers.iter().any(|l| l.topic == Topic::Firewall));
    assert!(a.verdicts.iter().all(|v| topic_visible(&r, v.topic)) && !a.verdicts.is_empty());
}

#[test]
fn windows_ssh_needs_the_server() {
    assert!(!tab_visible(&with_sshd(false), SecTab::Ssh));
    assert!(tab_visible(&with_sshd(true), SecTab::Ssh) && topic_visible(&with_sshd(true), Topic::Ssh));
}

#[test]
fn findings_about_missing_platform_parts_are_dropped() {
    let weak = Setting { key: "kernel.x".into(), status: Status::Warning, ..Default::default() };
    let titles = |p| {
        let mut r = report(p);
        r.security.kernel = vec![weak.clone()];
        analyze(&r).findings.iter().filter(|f| f.cat == "Çekirdek").count()
    };
    assert_eq!((titles(Platform::Linux), titles(Platform::Windows)), (1, 0));
}

/// Not installed and not permitted are different from "not on this platform": both stay visible.
#[test]
fn missing_data_stays_visible() {
    let mut linux = report(Platform::Linux);
    linux.meta.unavailable = vec![Feature::AccessControl, Feature::Ssh, Feature::Terminal];
    assert!(tab_visible(&linux, SecTab::Access) && tab_visible(&linux, SecTab::Ssh));
    assert!(target_visible(&linux, Target::Terminal));
    let mut win = report(Platform::Windows);
    win.meta.denied = vec![Feature::AuthFailures];
    let a = analyze(&win);
    let brute = a.verdicts.iter().find(|v| v.topic == Topic::Brute).unwrap();
    assert_eq!((brute.sev, brute.headline.as_str()), (Sev::Info, "Bilinmiyor"));
}
