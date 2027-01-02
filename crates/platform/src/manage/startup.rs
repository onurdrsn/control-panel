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

use crate::elevate::{STORE, STORE_REFUSAL};
use cp_core::model::{Account, StartupItem};

/// A packaged app writes to a private copy of HKCU, so a change would look done but do nothing.
fn writable() -> Result<(), String> {
    if STORE { Err(STORE_REFUSAL.into()) } else { Ok(()) }
}

/// Startup items visible to the current user.
pub fn items() -> Vec<StartupItem> {
    imp::items()
}

/// Enable or disable one item by its id. No elevation is ever needed:
/// system-wide entries are overridden per user (XDG / StartupApproved / launchctl).
pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    writable()?;
    imp::toggle(id, enable)
}

/// Create (`original` empty) or update a startup program of the current user.
pub fn save(item: &StartupItem, original: &str) -> Result<String, String> {
    writable()?;
    let one_line = |s: &str| !s.contains(['\n', '\r']);
    if item.name.trim().is_empty() || item.command.trim().is_empty() {
        return Err("Ad ve komut boş olamaz".into());
    }
    if ![&item.name, &item.command, &item.comment].iter().all(|s| one_line(s)) {
        return Err("Alanlar tek satır olmalı".into());
    }
    imp::save(item, original)
}

/// Remove a startup program (system-wide entries are hidden for the current user instead).
pub fn delete(id: &str) -> Result<String, String> {
    writable()?;
    imp::delete(id)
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
    pub fn save(_: &StartupItem, _: &str) -> Result<String, String> {
        Err("desteklenmiyor".into())
    }
    pub fn delete(_: &str) -> Result<String, String> {
        Err("desteklenmiyor".into())
    }
}
