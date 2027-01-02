/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/system.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Changes of critical Windows settings, found by comparing two    */
/*            snapshots.                                                      */
/*                                                                            */
/* ************************************************************************** */

//! Changes of critical Windows settings, found by comparing two snapshots.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Watched place. Several registry keys of one kind share an area.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Area {
    #[default]
    Hosts,
    StartupFolder,
    Tasks,
    Services,
    RunKeys,
    Winlogon,
    ImageOptions,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Removed,
    #[default]
    Changed,
}

/// One difference; `epoch` is when it was noticed, not when it was made.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SystemChange {
    pub epoch: i64,
    pub time: String,
    pub area: Area,
    pub kind: ChangeKind,
    pub item: String,
    pub old: String,
    pub new: String,
}

/// Item name → value.
pub type Items = BTreeMap<String, String>;

/// What is kept on disk between two runs.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Snapshot {
    /// When the first snapshot was taken.
    pub baseline: i64,
    pub areas: BTreeMap<Area, Items>,
    pub changes: Vec<SystemChange>,
}

/// The part shown in the report.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct SystemChanges {
    pub baseline: String,
    /// The baseline was created just now: there is nothing to compare with yet.
    pub first_run: bool,
    /// Places that could not be read this time.
    pub unread: Vec<Area>,
    pub items: Vec<SystemChange>,
}

/// Noticed changes kept on disk (the newest ones).
const KEEP: usize = 1000;

fn compare(area: Area, old: &Items, new: &Items, epoch: i64) -> Vec<SystemChange> {
    let change = |kind, item: &str, old: &str, new: &str| SystemChange {
        epoch,
        time: crate::text::fmt_epoch(epoch),
        area,
        kind,
        item: item.into(),
        old: old.into(),
        new: new.into(),
    };
    let gone = old.iter().filter(|(k, _)| !new.contains_key(*k));
    let gone = gone.map(|(k, v)| change(ChangeKind::Removed, k, v, ""));
    let rest = new.iter().filter_map(|(k, v)| match old.get(k) {
        None => Some(change(ChangeKind::Added, k, "", v)),
        Some(o) if o != v => Some(change(ChangeKind::Changed, k, o, v)),
        _ => None,
    });
    gone.chain(rest).collect()
}

impl Snapshot {
    /// Compare with what is there now and remember it. An area that could not be read (`None`)
    /// keeps its old items, so a failed query never looks like a mass removal; an area read for
    /// the first time only becomes part of the baseline.
    pub fn update(&mut self, now: Vec<(Area, Option<Items>)>, epoch: i64) {
        if self.baseline == 0 {
            self.baseline = epoch;
        }
        for (area, items) in now {
            let Some(items) = items else { continue };
            if let Some(old) = self.areas.get(&area) {
                self.changes.extend(compare(area, old, &items, epoch));
            }
            self.areas.insert(area, items);
        }
        let extra = self.changes.len().saturating_sub(KEEP);
        self.changes.drain(..extra);
    }
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;
