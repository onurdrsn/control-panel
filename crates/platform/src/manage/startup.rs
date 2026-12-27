/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/manage/startup.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Startup programs: listing (current user and, for the collector, */
/*            every user) and toggling.                                       */
/*                                                                            */
/* ************************************************************************** */

//! Startup programs: listing (current user and, for the collector, every user) and toggling.

use cp_core::model::{Account, StartupItem};

/// Startup items visible to the current user.
pub fn items() -> Vec<StartupItem> {
    imp::items()
}

/// Enable or disable one item by its id. No elevation is ever needed:
/// system-wide entries are overridden per user (XDG / StartupApproved / launchctl).
pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    imp::toggle(id, enable)
}

/// Collector view: system entries plus every human account's own entries.
pub fn system_items(accounts: &[Account]) -> Vec<StartupItem> {
    imp::system_items(accounts)
}

#[cfg(target_os = "linux")]
use crate::linux::startup as imp;
#[cfg(target_os = "macos")]
use crate::macos::startup as imp;
#[cfg(windows)]
use crate::windows::startup as imp;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod imp {
    use super::*;
    pub fn items() -> Vec<StartupItem> {
        Vec::new()
    }
    pub fn toggle(_: &str, _: bool) -> Result<(), String> {
        Err("desteklenmiyor".into())
    }
    pub fn system_items(_: &[Account]) -> Vec<StartupItem> {
        Vec::new()
    }
}
