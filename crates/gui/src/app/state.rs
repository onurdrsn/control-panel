/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/state.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Mutable UI state that is not part of the report: filters,       */
/*            sorting, management lists.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Mutable UI state that is not part of the report: filters, sorting, management lists.

use crate::widgets::SortState;
use cp_core::model::{CronEntry, Scope, StartupItem, Timer, Unit, UnitDetail};
use cp_platform::docker::Snapshot;
use std::collections::HashMap;

/// Per-page search text, boolean filters and table sort orders.
#[derive(Default)]
pub struct Filters {
    text: HashMap<&'static str, String>,
    flags: HashMap<&'static str, bool>,
    pub sort: SortState,
}

impl Filters {
    pub fn text(&mut self, k: &'static str) -> &mut String {
        self.text.entry(k).or_default()
    }

    pub fn get(&self, k: &'static str) -> String {
        self.text.get(k).cloned().unwrap_or_default()
    }

    pub fn flag(&mut self, k: &'static str) -> &mut bool {
        self.flags.entry(k).or_default()
    }

    pub fn is(&self, k: &'static str) -> bool {
        self.flags.get(k).copied().unwrap_or(false)
    }
}

/// Data of the management pages, loaded lazily without privileges.
#[derive(Default)]
pub struct Manage {
    pub units: HashMap<Scope, Vec<Unit>>,
    pub unit_errors: HashMap<Scope, String>,
    pub scope: Scope,
    pub startup: Option<Vec<StartupItem>>,
    pub docker: Option<Snapshot>,
    pub logs: Option<(String, Result<String, String>)>,
    pub unit_detail: Option<(String, Result<UnitDetail, String>)>,
    pub user_cron: Vec<CronEntry>,
    pub user_timers: Vec<Timer>,
    pub schedule_loaded: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_default_to_empty() {
        let mut f = Filters::default();
        assert_eq!(f.get("x"), "");
        f.text("x").push_str("ssh");
        *f.flag("only") = true;
        assert_eq!(f.get("x"), "ssh");
        assert!(f.is("only") && !f.is("other"));
    }
}
