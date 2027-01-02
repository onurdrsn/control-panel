/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/known_tests.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for the notes on system accounts.                         */
/*                                                                            */
/* ************************************************************************** */

//! Tests for the notes on system accounts.

use super::*;
use crate::model::{Login, Report};

fn win(name: &str, sid: &str) -> Option<(KnownAccount, bool)> {
    known_account(Platform::Windows, name, sid).map(|n| (n.kind, n.by_name))
}

#[test]
fn sid_decides() {
    assert_eq!(win("UMFD-0", "S-1-5-96-0-0"), Some((KnownAccount::FontDriver, false)));
    assert_eq!(win("DWM-3", "S-1-5-90-0-3"), Some((KnownAccount::WindowManager, false)));
    // A person who named the account like the driver is not explained away.
    assert_eq!(win("UMFD-0", "S-1-5-21-1-2-3-1001"), None);
    assert_eq!(win("DWM-1", "S-1-5-900-1"), None);
    assert_eq!(win("ayse", "S-1-5-21-1-2-3-1001"), None);
}

#[test]
fn names_are_marked_as_such() {
    assert_eq!(win("umfd-1", ""), Some((KnownAccount::FontDriver, true)));
    assert_eq!(win("CodexSandboxOffline", "S-1-5-21-1-2-3-1002"), Some((KnownAccount::CodexSandbox, true)));
    assert_eq!(win("CodexSandboxOnline", ""), Some((KnownAccount::CodexSandbox, true)));
    assert_eq!(win("CodexSandboxOther", ""), None);
    assert_eq!(win("ğüş", ""), None);
    assert_eq!(known_account(Platform::Linux, "UMFD-0", ""), None);
}

#[test]
fn old_reports_without_sids_still_load() {
    let old = r#"{"meta":{"platform":"windows"},"activity":{"logins":[{"user":"DWM-1","tty":"konsol"}]},
        "security":{"accounts":[{"name":"ayse"}]}}"#;
    let r: Report = serde_json::from_str(old).unwrap();
    assert_eq!(
        r.activity.logins[0],
        Login { user: "DWM-1".into(), tty: "konsol".into(), ..Default::default() }
    );
    assert!(r.security.accounts[0].sid.is_empty());
}

#[test]
fn a_note_changes_neither_findings_nor_score() {
    let report = |sid: &str| {
        let mut r = Report::default();
        r.meta.platform = Platform::Windows;
        r.activity.logins = vec![Login {
            user: "UMFD-0".into(),
            host: "203.0.113.5".into(),
            sid: sid.into(),
            ..Default::default()
        }];
        crate::analysis::analyze(&r)
    };
    let (known, unknown) = (report("S-1-5-96-0-0"), report("S-1-5-21-1-2-3-1001"));
    assert_eq!((known.score, &known.findings), (unknown.score, &unknown.findings));
    assert!(!known.findings.is_empty());
}
