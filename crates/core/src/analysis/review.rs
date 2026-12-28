/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/review.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Acknowledged findings ("I have seen this"): kept out of the     */
/*            score until something new happens.                              */
/*                                                                            */
/* ************************************************************************** */

//! Acknowledged findings ("I have seen this"): kept out of the score until something new happens.

use super::Finding;
use crate::model::Change;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Key prefix of change findings (`change:<audit key>`); acknowledged up to a moment.
pub const CHANGE: &str = "change:";

/// Executables whose changes are the user's own, made through this app's root helper.
/// The audit log records the real executable path, so a renamed copy elsewhere does not match.
pub const TRUSTED_EXE: &[&str] = &["/usr/local/libexec/control-panel/control-panel-helper"];

/// What the user acknowledged: finding key → epoch seconds of the acknowledgement.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Review {
    pub acked: BTreeMap<String, i64>,
}

impl Review {
    pub fn ack(&mut self, key: &str, now: i64) {
        self.acked.insert(key.to_string(), now);
    }

    pub fn unack(&mut self, key: &str) {
        self.acked.remove(key);
    }

    /// Change events after the acknowledgement of `key` (all of them when never acknowledged).
    pub fn is_new(&self, key: &str, c: &Change) -> bool {
        self.acked.get(key).is_none_or(|t| c.epoch > *t)
    }

    /// Split findings into (open, acknowledged). Change findings are rebuilt by their rule from
    /// the events after the acknowledgement, so they always stay open.
    pub fn split(&self, all: Vec<Finding>) -> (Vec<Finding>, Vec<Finding>) {
        all.into_iter().partition(|f| f.is_change() || !self.acked.contains_key(&f.key))
    }
}

/// A change made by the app's own helper (the user's deliberate action).
pub fn is_own(c: &Change) -> bool {
    TRUSTED_EXE.contains(&c.exe.as_str())
}
