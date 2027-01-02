/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/system_tests.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for the system snapshot comparison.                       */
/*                                                                            */
/* ************************************************************************** */

//! Tests for the system snapshot comparison.

use super::*;

fn items(v: &[(&str, &str)]) -> Option<Items> {
    Some(v.iter().map(|(k, x)| (k.to_string(), x.to_string())).collect())
}

#[test]
fn first_run_is_only_a_baseline() {
    let mut s = Snapshot::default();
    s.update(vec![(Area::Services, items(&[("a", "1")]))], 100);
    assert_eq!((s.baseline, s.changes.len()), (100, 0));
    s.update(vec![(Area::Services, items(&[("a", "1")]))], 200);
    assert_eq!((s.baseline, s.changes.len()), (100, 0));
}

#[test]
fn added_removed_and_changed_items_carry_both_values() {
    let mut s = Snapshot::default();
    s.update(vec![(Area::RunKeys, items(&[("keep", "x"), ("gone", "g"), ("edit", "old")]))], 100);
    s.update(vec![(Area::RunKeys, items(&[("keep", "x"), ("edit", "new"), ("more", "m")]))], 200);
    let got: Vec<_> =
        s.changes.iter().map(|c| (c.kind, c.item.as_str(), c.old.as_str(), c.new.as_str())).collect();
    assert_eq!(
        got,
        [
            (ChangeKind::Removed, "gone", "g", ""),
            (ChangeKind::Changed, "edit", "old", "new"),
            (ChangeKind::Added, "more", "", "m"),
        ]
    );
    assert!(s.changes.iter().all(|c| c.epoch == 200 && !c.time.is_empty()));
}

#[test]
fn unreadable_areas_are_not_reported_as_removed() {
    let mut s = Snapshot::default();
    s.update(vec![(Area::Tasks, items(&[("t", "1")])), (Area::Hosts, None)], 100);
    s.update(vec![(Area::Tasks, None), (Area::Hosts, items(&[("127.0.0.1 x", "")]))], 200);
    assert!(s.changes.is_empty());
    s.update(vec![(Area::Tasks, items(&[]))], 300);
    assert_eq!(s.changes.len(), 1);
}

#[test]
fn history_survives_the_disk_and_stays_bounded() {
    let mut s = Snapshot::default();
    for i in 0..600 {
        s.update(vec![(Area::Winlogon, items(&[(&format!("v{i}"), "x")]))], 100 + i);
    }
    assert_eq!(s.changes.len(), KEEP);
    assert_eq!(s.changes.last().unwrap().epoch, 699);
    let back: Snapshot = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    assert!(serde_json::from_str::<Snapshot>("{\"areas\": [").is_err());
}
